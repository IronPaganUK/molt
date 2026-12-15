//! Molt — extract archives without doubling your disk usage.
//!
//! The archive sheds its skin as files emerge: entries are extracted in
//! on-disk order, verified where the format allows it, and the compressed
//! bytes they occupied are hole-punched away, freeing that space
//! immediately. Peak overhead is roughly one entry, not the whole payload.
//!
//! Multiple archives can be given at once ("group molt"): they're molted
//! one after another, each consumed on success.

use molt_core::formats::{self, Event, Existing};
use molt_core::util::{fresh_dir, human};

use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::exit;

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Options {
    archives: Vec<PathBuf>,
    out_dir: Option<PathBuf>, // None = per-archive default (folder next to it)
    keep: bool,               // extract normally, never touch the archive
    dry_run: bool,            // report the space profile, extract nothing
    yes: bool,                // skip the destructive-operation confirmation
    password: Option<String>,
    existing: Option<OnExisting>, // None = ask (or skip when we can't ask)
}

/// What to do when files are already where the archive would put them.
#[derive(Clone, Copy, PartialEq)]
enum OnExisting {
    Skip,
    Replace,
    NewFolder,
}

fn usage() -> ! {
    eprintln!(
        "molt {VERSION} — extract archives without doubling your disk usage

USAGE:
    molt <archive>... [OPTIONS]

Give several archives to molt them all in turn (each consumed on success).

Formats: zip, 7z, rar, tar, tar.gz/tgz, tar.bz2, tar.xz, tar.zst,
         and bare .gz/.bz2/.xz/.zst files (detected by content).

OPTIONS:
    -o, --output <DIR>   Destination (one archive: extract here; several:
                         a subfolder per archive). Default: next to each archive.
    -k, --keep           Normal extraction; leave the archive untouched
    -n, --dry-run        Show the space profile without extracting
    -y, --yes            Don't ask for confirmation before consuming
    -p, --password <PW>  Password for encrypted zip/7z/rar (prompted if omitted)
    -e, --existing <WHAT>
                         Files already in the destination: skip, replace,
                         or new (extract into a new folder). Default: ask,
                         or skip when it can't ask (-y or no terminal)
    -h, --help           Show this help

By default Molt CONSUMES each archive as it extracts: entries are
verified where the format carries a checksum, then their compressed
bytes are freed from disk. When extraction finishes the archive file is
deleted. There is no undo. Existing files are never replaced unless you
say so, and an archive with skipped files is kept."
    );
    exit(2);
}

fn parse_args() -> Options {
    let mut archives: Vec<PathBuf> = Vec::new();
    let mut out_dir: Option<PathBuf> = None;
    let mut password: Option<String> = None;
    let mut existing: Option<OnExisting> = None;
    let (mut keep, mut dry_run, mut yes) = (false, false, false);

    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => usage(),
            "-k" | "--keep" => keep = true,
            "-n" | "--dry-run" => dry_run = true,
            "-y" | "--yes" => yes = true,
            "-o" | "--output" => {
                out_dir = Some(PathBuf::from(args.next().unwrap_or_else(|| usage())))
            }
            "-p" | "--password" => password = Some(args.next().unwrap_or_else(|| usage())),
            "-e" | "--existing" => {
                existing = Some(match args.next().as_deref() {
                    Some("skip") => OnExisting::Skip,
                    Some("replace") => OnExisting::Replace,
                    Some("new") => OnExisting::NewFolder,
                    _ => usage(),
                })
            }
            _ if a.starts_with('-') => usage(),
            _ => archives.push(PathBuf::from(a)),
        }
    }

    if archives.is_empty() {
        usage();
    }
    Options { archives, out_dir, keep, dry_run, yes, password, existing }
}

/// Destination directory for one archive, honoring `-o` and the batch size.
fn out_dir_for(opts: &Options, archive: &Path) -> PathBuf {
    // "game.tar.gz" → "game", "game.zip" → "game"
    let mut stem = archive.file_stem().map(PathBuf::from).unwrap_or_default();
    if stem.extension().is_some_and(|e| e.eq_ignore_ascii_case("tar")) {
        stem = stem.with_extension("");
    }
    match &opts.out_dir {
        // A single archive with -o extracts straight into that directory.
        Some(d) if opts.archives.len() == 1 => d.clone(),
        // Several archives with -o each get their own subfolder under it.
        Some(d) => d.join(stem),
        None => archive.with_file_name(stem),
    }
}

fn main() {
    let opts = parse_args();
    if let Err(e) = run(&opts) {
        eprintln!("molt: error: {e}");
        exit(1);
    }
}

/// Ask for a password on the terminal (no echo). Errors out rather than
/// looping forever when stdin isn't interactive (e.g. scripted runs).
fn prompt_password(msg: &str) -> io::Result<String> {
    rpassword::prompt_password(msg).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("password required — pass it with --password ({e})"),
        )
    })
}

fn run(opts: &Options) -> io::Result<()> {
    let multi = opts.archives.len() > 1;

    if opts.dry_run {
        for archive in &opts.archives {
            print_profile(opts, archive)?;
        }
        return Ok(());
    }

    // One confirmation for the whole batch.
    if !opts.keep && !opts.yes {
        if multi {
            eprint!(
                "\nMolt will CONSUME {} archives as it extracts (no undo).\n\
                 Entries are verified before their bytes are freed, where the\n\
                 format carries a checksum.\n\
                 Proceed? [y/N] ",
                opts.archives.len()
            );
        } else {
            eprint!(
                "\nMolt will CONSUME this archive as it extracts (no undo).\n\
                 Entries are verified before their bytes are freed, where the\n\
                 format carries a checksum.\n\
                 Proceed? [y/N] "
            );
        }
        io::stderr().flush()?;
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        if !matches!(line.trim(), "y" | "Y" | "yes") {
            println!("aborted — nothing touched.");
            return Ok(());
        }
    }

    let mut password = opts.password.clone();
    let mut failures = 0usize;
    let mut consumed = 0usize;
    let started = std::time::Instant::now();

    for (i, archive) in opts.archives.iter().enumerate() {
        if multi {
            println!("\n=== [{}/{}] {} ===", i + 1, opts.archives.len(), archive.display());
        }
        match molt_one(opts, archive, &mut password) {
            Ok(true) => consumed += 1,
            Ok(false) => {}
            Err(e) => {
                eprintln!("molt: {}: {e}", archive.display());
                failures += 1;
            }
        }
    }

    if multi {
        println!(
            "\nbatch done in {:.1?} — {}/{} archives consumed{}.",
            started.elapsed(),
            consumed,
            opts.archives.len(),
            if failures > 0 { format!(", {failures} failed") } else { String::new() }
        );
    }
    if failures > 0 {
        exit(1);
    }
    Ok(())
}

/// Ask what to do about files already in the destination.
/// `None` means quit without touching anything.
fn ask_existing(out_dir: &Path, count: usize, example: &str) -> io::Result<Option<OnExisting>> {
    if count == 1 {
        eprintln!("\n{example} is already in {}.", out_dir.display());
    } else {
        eprintln!(
            "\n{count} files are already in {} (e.g. {example}).",
            out_dir.display()
        );
    }
    let them = if count == 1 { "it" } else { "them" };
    loop {
        eprint!("[s]kip {them}, [r]eplace {them}, extract to a [n]ew folder, or [q]uit? [S/r/n/q] ");
        io::stderr().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            return Ok(None);
        }
        match line.trim().to_ascii_lowercase().as_str() {
            "" | "s" | "skip" => return Ok(Some(OnExisting::Skip)),
            "r" | "replace" => return Ok(Some(OnExisting::Replace)),
            "n" | "new" => return Ok(Some(OnExisting::NewFolder)),
            "q" | "quit" => return Ok(None),
            _ => {}
        }
    }
}

/// Print the space profile for one archive (dry run).
fn print_profile(opts: &Options, archive: &Path) -> io::Result<()> {
    let archive_size = fs::metadata(archive)?.len();
    let backend = formats::open_with_password(archive, opts.password.as_deref())?;
    let total = backend.total_uncompressed();
    println!("molt {VERSION}");
    println!("archive     : {} ({}, {})", archive.display(), backend.kind(), human(archive_size));
    println!("entries     : {}", backend.entries().len());
    println!("extracted   : {} total", human(total));
    println!(
        "peak needed : ~{}   (classic extraction: {})",
        human(backend.peak_estimate()),
        human(archive_size + total)
    );
    println!("dry run — nothing extracted.");
    Ok(())
}

/// Molt a single archive. Returns `Ok(true)` when the archive was consumed,
/// `Ok(false)` when it was kept (e.g. `--keep` or a failure left it intact).
/// `password` carries a working password forward to the next archive.
fn molt_one(
    opts: &Options,
    archive: &Path,
    password: &mut Option<String>,
) -> io::Result<bool> {
    let archive_size = fs::metadata(archive)?.len();
    let mut out_dir = out_dir_for(opts, archive);
    let may_prompt = !opts.yes;

    // Open, prompting for a password if the archive is encrypted.
    let mut backend = loop {
        match formats::open_with_password(archive, password.as_deref()) {
            Ok(b) => {
                if b.needs_password() {
                    if !may_prompt {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidInput,
                            "archive is encrypted — pass the password with --password",
                        ));
                    }
                    *password = Some(prompt_password("Archive is encrypted. Password: ")?);
                    continue;
                }
                break b;
            }
            Err(e) if formats::is_password_error(&e) => {
                if !may_prompt {
                    return Err(e);
                }
                eprintln!("molt: {e}");
                *password = Some(prompt_password("Password: ")?);
            }
            Err(e) => return Err(e),
        }
    };

    // Files already where this archive would put them.
    let clash = backend.existing_files(&out_dir, None);
    let mut existing = Existing::Skip;
    if !clash.is_empty() {
        let choice = match opts.existing {
            Some(c) => c,
            None if may_prompt && io::stdin().is_terminal() => {
                match ask_existing(&out_dir, clash.len(), &backend.entries()[clash[0]].name)? {
                    Some(c) => c,
                    None => {
                        println!("aborted — nothing touched.");
                        return Ok(false);
                    }
                }
            }
            None => {
                eprintln!(
                    "molt: note: {} file{} already in {}, skipping {} (use --existing to choose)",
                    clash.len(),
                    if clash.len() == 1 { " is" } else { "s are" },
                    out_dir.display(),
                    if clash.len() == 1 { "it" } else { "them" },
                );
                OnExisting::Skip
            }
        };
        match choice {
            OnExisting::Skip => {}
            OnExisting::Replace => existing = Existing::Replace,
            OnExisting::NewFolder => {
                out_dir = fresh_dir(&out_dir);
                println!("extracting to {}", out_dir.display());
            }
        }
    }

    let file_count = backend.entries().iter().filter(|e| !e.is_dir).count();
    let total_uncompressed = backend.total_uncompressed();

    println!(
        "archive     : {} ({}, {})",
        archive.display(),
        backend.kind(),
        human(archive_size)
    );
    println!("extracted   : {} total", human(total_uncompressed));

    let started = std::time::Instant::now();
    let mut freed: u64 = 0;
    let mut done: usize = 0;
    let names: Vec<String> = backend.entries().iter().map(|e| e.name.clone()).collect();
    let dirs: Vec<bool> = backend.entries().iter().map(|e| e.is_dir).collect();

    let summary = backend.extract(
        &formats::ExtractOptions {
            out_dir: &out_dir,
            selected: None,
            molt: !opts.keep,
            existing,
        },
        &mut |ev| match ev {
            Event::Started { .. } => {}
            Event::Done { index } => {
                if !dirs[index] {
                    done += 1;
                    println!(
                        "[{:>4}/{file_count}] {}  ({} freed)",
                        done.min(file_count),
                        names[index],
                        human(freed)
                    );
                }
            }
            Event::Resumed { index } => {
                if !dirs[index] {
                    done += 1;
                    println!(
                        "[{:>4}/{file_count}] {}  (already extracted in an earlier run)",
                        done.min(file_count),
                        names[index]
                    );
                }
            }
            Event::Skipped { index } => {
                done += 1;
                println!(
                    "[{:>4}/{file_count}] {}  (skipped, already there)",
                    done.min(file_count),
                    names[index]
                );
            }
            Event::Freed { bytes, .. } => freed += bytes,
            Event::Error { index, message } => {
                eprintln!("molt: {}: {message}", names.get(index).map_or("?", |s| s));
            }
            Event::Note(msg) => eprintln!("molt: note: {msg}"),
        },
    )?;

    drop(backend);

    if summary.all_out {
        fs::remove_file(archive)?;
        println!(
            "done in {:.1?} — {} extracted, {} freed, archive consumed{}.",
            started.elapsed(),
            human(total_uncompressed),
            human(archive_size),
            if summary.resumed > 0 {
                format!(" ({} entries were already out from an earlier run)", summary.resumed)
            } else {
                String::new()
            }
        );
        Ok(true)
    } else if opts.keep {
        println!(
            "done in {:.1?} — {} extracted, archive kept{}{}.",
            started.elapsed(),
            human(total_uncompressed),
            if summary.failed > 0 {
                format!(" ({} entries failed)", summary.failed)
            } else {
                String::new()
            },
            if summary.skipped > 0 {
                format!(" ({} skipped, already there)", summary.skipped)
            } else {
                String::new()
            }
        );
        if summary.failed > 0 {
            return Err(io::Error::new(io::ErrorKind::Other, "some entries failed"));
        }
        Ok(false)
    } else {
        println!(
            "done in {:.1?} — {} freed so far{}.",
            started.elapsed(),
            human(summary.freed),
            if summary.failed == 0 && summary.skipped > 0 {
                format!(
                    ", {} file{} skipped because {} already there — archive kept",
                    summary.skipped,
                    if summary.skipped == 1 { "" } else { "s" },
                    if summary.skipped == 1 { "it was" } else { "they were" }
                )
            } else if summary.failed > 0 {
                format!(
                    ", {} entr{} failed — archive kept",
                    summary.failed,
                    if summary.failed == 1 { "y" } else { "ies" }
                )
            } else {
                String::from(", archive kept")
            }
        );
        if summary.failed > 0 {
            return Err(io::Error::new(io::ErrorKind::Other, "some entries failed"));
        }
        Ok(false)
    }
}
