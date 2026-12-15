//! Round-trip tests: build an archive, molt it, verify the payload came out
//! intact and the archive was consumed (or kept, when that's the contract).

use molt_core::formats::{self, Event, ExtractOptions};
use std::fs;
use std::io::Write;
use std::path::Path;

/// (name, payload) — mix of compressible, incompressible, and nested paths.
fn payload() -> Vec<(&'static str, Vec<u8>)> {
    let mut rand = Vec::with_capacity(300_000);
    let mut x: u64 = 0x2545F4914F6CDD1D;
    for _ in 0..300_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        rand.push(x as u8);
    }
    vec![
        ("big1.txt", b"molt test line of compressible text\n".repeat(9000).to_vec()),
        ("data/big2.txt", b"another compressible payload here\n".repeat(8000).to_vec()),
        ("data/rand.bin", rand),
        ("small.txt", b"hello\n".to_vec()),
    ]
}

fn verify_out(out_dir: &Path) {
    for (name, data) in payload() {
        let got = fs::read(out_dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(got, data, "{name} content mismatch");
    }
}

fn extract_all(archive: &Path, out_dir: &Path, molt_mode: bool) -> formats::Summary {
    let mut backend = formats::open(archive).expect("open backend");
    let summary = backend
        .extract(
            &ExtractOptions { out_dir, selected: None, molt: molt_mode, existing: Default::default() },
            &mut |_| {},
        )
        .expect("extract");
    drop(backend);
    if summary.all_out {
        fs::remove_file(archive).expect("delete consumed archive");
    }
    summary
}

fn make_zip(path: &Path) {
    let mut w = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let opts = zip::write::SimpleFileOptions::default();
    for (name, data) in payload() {
        w.start_file(name, opts).unwrap();
        w.write_all(&data).unwrap();
    }
    w.finish().unwrap();
}

#[test]
fn zip64_headers_roundtrip() {
    // Forces zip64 extra fields on small files, so the zip64 code paths run
    // on every test run without needing gigabytes of disk.
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.zip");
    let out = dir.path().join("out");
    let mut w = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
    let opts = zip::write::SimpleFileOptions::default().large_file(true);
    for (name, data) in payload() {
        w.start_file(name, opts).unwrap();
        w.write_all(&data).unwrap();
    }
    w.finish().unwrap();

    let summary = extract_all(&archive, &out, true);
    assert_eq!(summary.failed, 0);
    assert!(summary.all_out);
    assert!(!archive.exists());
    verify_out(&out);
}

/// Fills `buf` with the next chunk of a repeatable pseudo-random stream.
fn fill_stream(state: &mut u64, buf: &mut [u8]) {
    for chunk in buf.chunks_mut(8) {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        chunk.copy_from_slice(&state.to_le_bytes()[..chunk.len()]);
    }
}

/// A real zip64 archive: one entry over 4 GiB, and entries after it that
/// start past the 4 GiB mark. Needs about 10 GB of free disk, so it only
/// runs when asked: `cargo test --release -- --ignored zip64_over_4gib`.
#[test]
#[ignore]
fn zip64_over_4gib_roundtrip() {
    const BIG: u64 = (4 << 30) + (512 << 20); // 4.5 GiB
    const CHUNK: usize = 8 << 20;
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("big.zip");
    let out = dir.path().join("out");

    let mut w = zip::ZipWriter::new(std::io::BufWriter::new(fs::File::create(&archive).unwrap()));
    let stored = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .large_file(true);
    w.start_file("big.bin", stored).unwrap();
    let mut state = 0x9E3779B97F4A7C15u64;
    let mut buf = vec![0u8; CHUNK];
    let mut left = BIG;
    while left > 0 {
        let n = left.min(CHUNK as u64) as usize;
        fill_stream(&mut state, &mut buf[..n]);
        w.write_all(&buf[..n]).unwrap();
        left -= n as u64;
    }
    for (name, data) in payload() {
        w.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(&data).unwrap();
    }
    w.finish().unwrap();
    assert!(fs::metadata(&archive).unwrap().len() > BIG);

    let summary = extract_all(&archive, &out, true);
    assert_eq!(summary.failed, 0);
    assert!(summary.all_out, "zip64 archive should be fully consumable");
    assert!(summary.freed >= BIG);
    assert!(!archive.exists());
    verify_out(&out);

    let mut got = std::io::BufReader::new(fs::File::open(out.join("big.bin")).unwrap());
    let mut state = 0x9E3779B97F4A7C15u64;
    let mut want = vec![0u8; CHUNK];
    let mut have = vec![0u8; CHUNK];
    let mut left = BIG;
    while left > 0 {
        let n = left.min(CHUNK as u64) as usize;
        fill_stream(&mut state, &mut want[..n]);
        std::io::Read::read_exact(&mut got, &mut have[..n]).unwrap();
        assert!(want[..n] == have[..n], "big.bin differs at offset {}", BIG - left);
        left -= n as u64;
    }
    assert_eq!(fs::metadata(out.join("big.bin")).unwrap().len(), BIG);
}

fn make_tar_gz(path: &Path) {
    let gz = flate2::write::GzEncoder::new(
        fs::File::create(path).unwrap(),
        flate2::Compression::default(),
    );
    let mut tar = tar::Builder::new(gz);
    for (name, data) in payload() {
        let mut h = tar::Header::new_gnu();
        h.set_size(data.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        tar.append_data(&mut h, name, data.as_slice()).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap();
}

#[test]
fn zip_molt_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.zip");
    let out = dir.path().join("out");
    make_zip(&archive);

    let summary = extract_all(&archive, &out, true);
    assert_eq!(summary.failed, 0);
    assert!(summary.all_out, "zip should be fully consumable");
    assert!(summary.freed > 0, "zip should free bytes as it goes");
    assert!(!archive.exists(), "archive should be gone");
    verify_out(&out);
}

#[test]
fn zip_keep_mode_leaves_archive() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.zip");
    let out = dir.path().join("out");
    make_zip(&archive);
    let before = fs::read(&archive).unwrap();

    let summary = extract_all(&archive, &out, false);
    assert_eq!(summary.failed, 0);
    assert!(!summary.all_out);
    assert_eq!(summary.freed, 0);
    assert_eq!(fs::read(&archive).unwrap(), before, "archive must be untouched");
    verify_out(&out);
}

#[test]
fn zip_partial_selection_keeps_unselected_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.zip");
    let out = dir.path().join("out");
    make_zip(&archive);

    let mut backend = formats::open(&archive).expect("open backend");
    let n = backend.entries().len();
    // Select only the first entry.
    let mut selected = vec![false; n];
    selected[0] = true;
    let summary = backend
        .extract(
            &ExtractOptions { out_dir: &out, selected: Some(&selected), molt: true, existing: Default::default() },
            &mut |_| {},
        )
        .expect("extract");
    assert_eq!(summary.failed, 0);
    assert!(!summary.all_out, "partial run must not consume the archive");
    drop(backend);

    // Resume: re-running skips the hollowed first entry, extracts the rest,
    // and finishes the job — including deleting the now-empty shell.
    let out2 = dir.path().join("out2");
    let mut backend = formats::open(&archive).expect("reopen backend");
    let mut resumed_events = 0;
    let summary2 = backend
        .extract(&ExtractOptions { out_dir: &out2, selected: None, molt: true, existing: Default::default() }, &mut |ev| {
            if let Event::Resumed { .. } = ev {
                resumed_events += 1;
            }
        })
        .expect("extract rest");
    assert_eq!(summary2.failed, 0, "hollowed entry must be skipped, not failed");
    assert_eq!(summary2.resumed, 1);
    assert_eq!(resumed_events, 1);
    assert!(summary2.all_out, "resumed run should finish the job");
    for (name, data) in payload().into_iter().skip(1) {
        assert_eq!(fs::read(out2.join(name)).unwrap(), data, "{name} mismatch");
    }
    // The first entry came out in run 1, not run 2.
    assert!(!out2.join(payload()[0].0).exists());
    drop(backend);
    fs::remove_file(&archive).unwrap();
}

#[test]
fn zip_corrupt_entry_is_not_punched_and_archive_kept() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.zip");
    let out = dir.path().join("out");
    make_zip(&archive);

    // Flip bytes around 60% in — lands inside an entry's compressed data.
    let mut data = fs::read(&archive).unwrap();
    let off = data.len() * 6 / 10;
    data[off] ^= 0xFF;
    data[off + 1] ^= 0xFF;
    fs::write(&archive, &data).unwrap();

    let mut errors = 0;
    let mut backend = formats::open(&archive).expect("open backend");
    let summary = backend
        .extract(
            &ExtractOptions { out_dir: &out, selected: None, molt: true, existing: Default::default() },
            &mut |ev| {
                if let Event::Error { .. } = ev {
                    errors += 1;
                }
            },
        )
        .expect("extract");
    assert!(summary.failed > 0, "corruption must be detected");
    assert_eq!(errors, summary.failed);
    assert!(!summary.all_out, "corrupt archive must be kept");
    assert!(archive.exists());
}

#[test]
fn tar_gz_molt_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.tar.gz");
    let out = dir.path().join("out");
    make_tar_gz(&archive);

    let backend = formats::open(&archive).expect("open backend");
    assert_eq!(backend.kind(), "tar.gz", "gz-wrapped tar must be sniffed as tar.gz");
    assert_eq!(backend.entries().len(), payload().len());
    drop(backend);

    let summary = extract_all(&archive, &out, true);
    assert_eq!(summary.failed, 0);
    assert!(summary.all_out);
    assert!(summary.freed > 0);
    assert!(!archive.exists());
    verify_out(&out);
}

#[test]
fn tar_gz_partial_selection_frees_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.tar.gz");
    let out = dir.path().join("out");
    make_tar_gz(&archive);

    let mut backend = formats::open(&archive).expect("open backend");
    let n = backend.entries().len();
    let mut selected = vec![true; n];
    selected[n - 1] = false;
    let mut noted = false;
    let summary = backend
        .extract(
            &ExtractOptions { out_dir: &out, selected: Some(&selected), molt: true, existing: Default::default() },
            &mut |ev| {
                if let Event::Note(_) = ev {
                    noted = true;
                }
            },
        )
        .expect("extract");
    assert_eq!(summary.failed, 0);
    assert_eq!(summary.freed, 0, "a partially-extracted stream must not be punched");
    assert!(!summary.all_out);
    assert!(noted, "user should be told why nothing was freed");
    assert!(archive.exists());
}

#[test]
fn bare_gz_single_file() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("big1.txt.gz");
    let out = dir.path().join("out");
    let data = b"molt test line of compressible text\n".repeat(9000);
    let mut gz = flate2::write::GzEncoder::new(
        fs::File::create(&archive).unwrap(),
        flate2::Compression::default(),
    );
    gz.write_all(&data).unwrap();
    gz.finish().unwrap();

    let backend = formats::open(&archive).expect("open backend");
    assert_eq!(backend.kind(), "gz");
    assert_eq!(backend.entries().len(), 1);
    assert_eq!(backend.entries()[0].name, "big1.txt");
    drop(backend);

    let summary = extract_all(&archive, &out, true);
    assert_eq!(summary.failed, 0);
    assert!(summary.all_out);
    assert_eq!(fs::read(out.join("big1.txt")).unwrap(), data);
    assert!(!archive.exists());
}

/// Put a file of our own where `name` would be extracted.
fn plant(out_dir: &Path, name: &str, data: &[u8]) {
    let p = out_dir.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

fn extract_with(
    archive: &Path,
    out_dir: &Path,
    existing: formats::Existing,
) -> (formats::Summary, Vec<usize>) {
    let mut backend = formats::open(archive).expect("open backend");
    let mut skipped = Vec::new();
    let summary = backend
        .extract(
            &ExtractOptions { out_dir, selected: None, molt: true, existing },
            &mut |ev| {
                if let Event::Skipped { index } = ev {
                    skipped.push(index);
                }
            },
        )
        .expect("extract");
    (summary, skipped)
}

#[test]
fn zip_existing_file_is_skipped_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.zip");
    let out = dir.path().join("out");
    make_zip(&archive);
    plant(&out, "data/big2.txt", b"mine, don't touch");

    let backend = formats::open(&archive).unwrap();
    assert_eq!(backend.existing_files(&out, None), vec![1]);
    drop(backend);

    let (summary, skipped) = extract_with(&archive, &out, formats::Existing::default());
    assert_eq!(skipped, vec![1]);
    assert_eq!(summary.skipped, 1);
    assert_eq!(summary.failed, 0);
    assert!(!summary.all_out, "an archive with a skipped file must be kept");
    assert_eq!(fs::read(out.join("data/big2.txt")).unwrap(), b"mine, don't touch");
    for (name, data) in payload() {
        if name != "data/big2.txt" {
            assert_eq!(fs::read(out.join(name)).unwrap(), data, "{name} mismatch");
        }
    }

    // The skipped entry's bytes are still in the archive: a second run
    // into a clean folder gets it out and finishes the job.
    let out2 = dir.path().join("out2");
    let (summary2, _) = extract_with(&archive, &out2, formats::Existing::default());
    assert_eq!(summary2.failed, 0);
    assert_eq!(summary2.resumed, 3);
    assert!(summary2.all_out);
    assert_eq!(fs::read(out2.join("data/big2.txt")).unwrap(), payload()[1].1);
}

#[test]
fn zip_existing_file_is_replaced_when_asked() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.zip");
    let out = dir.path().join("out");
    make_zip(&archive);
    plant(&out, "small.txt", b"old");

    let (summary, skipped) = extract_with(&archive, &out, formats::Existing::Replace);
    assert!(skipped.is_empty());
    assert!(summary.all_out);
    verify_out(&out);
}

#[test]
fn zip_resume_into_same_folder_is_not_a_clash() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.zip");
    let out = dir.path().join("out");
    make_zip(&archive);

    // Run 1: only the first entry, so it's extracted and hollowed.
    let mut backend = formats::open(&archive).unwrap();
    let mut selected = vec![false; backend.entries().len()];
    selected[0] = true;
    backend
        .extract(
            &ExtractOptions { out_dir: &out, selected: Some(&selected), molt: true, existing: Default::default() },
            &mut |_| {},
        )
        .unwrap();
    // Its file is Molt's own output from run 1, not something to protect.
    assert!(backend.existing_files(&out, None).is_empty());
    drop(backend);

    // Run 2 into the same folder resumes and finishes without skipping.
    let (summary, skipped) = extract_with(&archive, &out, formats::Existing::default());
    assert!(skipped.is_empty());
    assert_eq!(summary.resumed, 1);
    assert!(summary.all_out);
    verify_out(&out);
}

#[test]
fn tar_gz_skipped_file_stops_punching() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("t.tar.gz");
    let out = dir.path().join("out");
    make_tar_gz(&archive);
    plant(&out, "big1.txt", b"mine");

    let (summary, skipped) = extract_with(&archive, &out, formats::Existing::default());
    assert_eq!(skipped, vec![0]);
    assert_eq!(summary.freed, 0, "a stream with a skipped file must not be punched");
    assert!(!summary.all_out);
    assert_eq!(fs::read(out.join("big1.txt")).unwrap(), b"mine");
    assert_eq!(fs::read(out.join("small.txt")).unwrap(), b"hello\n");
}

#[test]
fn bare_gz_existing_file_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("big1.txt.gz");
    let out = dir.path().join("out");
    let mut gz = flate2::write::GzEncoder::new(
        fs::File::create(&archive).unwrap(),
        flate2::Compression::default(),
    );
    gz.write_all(b"from the archive").unwrap();
    gz.finish().unwrap();
    plant(&out, "big1.txt", b"mine");

    let (summary, skipped) = extract_with(&archive, &out, formats::Existing::default());
    assert_eq!(skipped, vec![0]);
    assert_eq!(summary.freed, 0);
    assert!(!summary.all_out);
    assert_eq!(fs::read(out.join("big1.txt")).unwrap(), b"mine");
}
