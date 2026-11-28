# Molt

**Extract archives without doubling your disk usage.**

Extracting a 100 GB game normally needs ~200 GB free: the archive *plus* the extracted files. Molt consumes the archive as it extracts — each file's compressed bytes are freed from disk the moment that file is safely out. Peak space needed drops from *archive + contents* to roughly *archive + one file*.

<p align="center"><img src="docs/images/overview.png" alt="Molt with a game backup open: eight files listed with their sizes, the destination folder, and the Keep archive / Consume archive switch" width="880"></p>

```
$ molt game.zip

molt 0.1.0
archive     : game.zip (492.8 MiB)
entries     : 5
extracted   : 648.4 MiB total
peak needed : ~654.9 MiB   (classic extraction: 1.1 GiB)

Molt will CONSUME this archive as it extracts (no undo).
Each entry is CRC-verified before its bytes are freed.
Proceed? [y/N] y

[   1/5] data/big1.txt  (123.2 MiB freed)
[   2/5] data/big3.txt  (246.4 MiB freed)
...
done in 5.2s — 648.4 MiB extracted, archive consumed.
```

## What it looks like

**Watch the archive shed its skin.** Each file turns green as it's verified and its space is given back, and the reclaimed counter climbs. When the last file is out, the archive is gone:

<p align="center"><img src="docs/images/molt.png" alt="Clicking Extract & consume, confirming, then each file in the list turning to Extracted · freed while the progress bar fills and the reclaimed counter climbs to 1.4 GiB" width="880"></p>

| Confirm before consuming | Done |
|---|---|
| <img src="docs/images/confirm.png" alt="The Consume this archive? confirmation, warning there's no undo"> | <img src="docs/images/done.png" alt="Every file extracted and freed, 1.4 GiB reclaimed"> |
| **Molt here, from the right-click menu** | **Start screen** |
| <img src="docs/images/molt-here.png" alt="The small Molt here dialog: 24 files will be extracted to the folder next to the archive"> | <img src="docs/images/empty.png" alt="Molt's start screen: drop an archive here, or open one"> |

<sub>Screenshots use demo archives.</sub>

## Download

From the [latest release](../../releases/latest):

- **Windows**: `molt-<version>-windows-x86_64.exe` — the Molt app as a single portable executable, no install needed. SmartScreen may warn on first run because the binary is unsigned; click **More info → Run anyway**.
- **Linux**: `molt-<version>-linux-x86_64.tar.gz` — the CLI.

(The Windows CLI isn't shipped as a release file — build it with `cargo build --release` if you want it.)

Releases are built automatically by GitHub Actions when a `v*` tag is pushed; the SHA-256 of each file is printed in the release notes.

### Checksums & VirusTotal

Verify a download: `Get-FileHash <file>` (Windows) or `sha256sum <file>` (Linux) and compare against the hash in the release notes. A file's VirusTotal report lives at `virustotal.com/gui/file/<sha-256>`.

> **Antivirus false positives.** Microsoft Defender's machine-learning heuristic (`Trojan:Win32/Wacatac.B!ml` and similar `!ml` verdicts) sometimes flags the Windows build. This is a false positive, and it's an *expected* one: molt's core job — zeroing a file's bytes on disk and then deleting it — looks behaviorally like a wiper to a naive classifier, and the binary is unsigned, which compounds it. The signal that it's benign: only the ML engine flags it, never the signature-based scanners, and every release is built in the open by GitHub Actions from the public source (the tag's Actions log shows the exact build, and the published SHA-256 lets you confirm your download is that byte-for-byte). If you want zero doubt, build it yourself with `cargo build --release --features gui` and check the hash. Reports are submitted to Microsoft for whitelisting as they appear; proper code-signing (the durable fix) is planned.

<!-- Per release: copy each file's hash from the release notes into the
     SHA-256 column below, and put the same hash into the VirusTotal link.
     Then move the table you're replacing down into the <details> block,
     newest-first. -->

**v9.2.1**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-9.2.1-windows-x86_64.exe` | `5f8a5ef888c2bd4a5fbb936b3a898acbb8193d93c67963a09f00241673728e57` | [report](https://www.virustotal.com/gui/file/5f8a5ef888c2bd4a5fbb936b3a898acbb8193d93c67963a09f00241673728e57) |
| `molt-9.2.1-linux-x86_64.tar.gz` | `6871c93a802bce79ed60cf794caad19b1ffd948c8f521b821c6a10bf6047babd` | [report](https://www.virustotal.com/gui/file/6871c93a802bce79ed60cf794caad19b1ffd948c8f521b821c6a10bf6047babd) |

<details>
<summary><b>Older versions</b> (click to expand)</summary>

**v9.1.1**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-9.1.1-windows-x86_64.exe` | `4443c74a2bdbd7565aaea6f8532d9bcfa0002ed23e788171eba834abc73b9b3e` | [report](https://www.virustotal.com/gui/file/4443c74a2bdbd7565aaea6f8532d9bcfa0002ed23e788171eba834abc73b9b3e) |
| `molt-9.1.1-linux-x86_64.tar.gz` | `661262a0bec8187399936b4d48a6be5b7be928cb936d925b0c273e7254b18b78` | [report](https://www.virustotal.com/gui/file/661262a0bec8187399936b4d48a6be5b7be928cb936d925b0c273e7254b18b78) |

**v8.1.1**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-8.1.1-windows-x86_64.exe` | `875526501d3cab323632207f8d268e1592c38668aad40551cf9fe1db64a1c9c1` | [report](https://www.virustotal.com/gui/file/875526501d3cab323632207f8d268e1592c38668aad40551cf9fe1db64a1c9c1) |
| `molt-8.1.1-linux-x86_64.tar.gz` | `ad484cd4e53383aa5ef3f49950455115ae23ebac73451725397ce3bb8d31069e` | [report](https://www.virustotal.com/gui/file/ad484cd4e53383aa5ef3f49950455115ae23ebac73451725397ce3bb8d31069e) |

**v7.3.6**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-7.3.6-windows-x86_64.exe` | `f115906de6ffe4ab6b0c47fc1ce0d7a24287adcc31ed4fef1623d5b44fa9fab9` | [report](https://www.virustotal.com/gui/file/f115906de6ffe4ab6b0c47fc1ce0d7a24287adcc31ed4fef1623d5b44fa9fab9) |
| `molt-7.3.6-linux-x86_64.tar.gz` | `e7de52ae287223f71199b00aac64474e979504e5fc105a424568907e1747b193` | [report](https://www.virustotal.com/gui/file/e7de52ae287223f71199b00aac64474e979504e5fc105a424568907e1747b193) |

**v7.3.5**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-7.3.5-windows-x86_64.exe` | `4bc47a950094565192b1f6de5e3d99a5861b6a64992a38aad9ef81c76fc6bf07` | [report](https://www.virustotal.com/gui/file/4bc47a950094565192b1f6de5e3d99a5861b6a64992a38aad9ef81c76fc6bf07) |
| `molt-7.3.5-linux-x86_64.tar.gz` | `b90d30203caf6780686c1e3e3dbc535d8fb1ab7b4a301f2d17e08d5bc51abe29` | [report](https://www.virustotal.com/gui/file/b90d30203caf6780686c1e3e3dbc535d8fb1ab7b4a301f2d17e08d5bc51abe29) |

**v7.3.4**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-7.3.4-windows-x86_64.exe` | `2a02da647069c7921c6e3194ad7cca005fa994f8ac9195d32f87fae36538688e` | [report](https://www.virustotal.com/gui/file/2a02da647069c7921c6e3194ad7cca005fa994f8ac9195d32f87fae36538688e) |
| `molt-7.3.4-linux-x86_64.tar.gz` | `5bbb435116c7930907fa49feee1ad15912d3ac97504927f0fb864d1aae89dde3` | [report](https://www.virustotal.com/gui/file/5bbb435116c7930907fa49feee1ad15912d3ac97504927f0fb864d1aae89dde3) |

**v7.3.3**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-7.3.3-windows-x86_64.exe` | `477587de0fade92eb4104c60a882a9270460714c6e86d0b9fd5a5bc4fca74f37` | [report](https://www.virustotal.com/gui/file/477587de0fade92eb4104c60a882a9270460714c6e86d0b9fd5a5bc4fca74f37) |
| `molt-7.3.3-linux-x86_64.tar.gz` | `13e296d644147a47e3562241542ccc1042eaa2edc14cc1b2d6a462d03213890d` | [report](https://www.virustotal.com/gui/file/13e296d644147a47e3562241542ccc1042eaa2edc14cc1b2d6a462d03213890d) |

**v7.3.2**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-7.3.2-windows-x86_64.exe` | `bacc2a6f8a2e9cbbd76d12c886a0392beae96cde761356b0728b1e5ca11ca1a3` | [report](https://www.virustotal.com/gui/file/bacc2a6f8a2e9cbbd76d12c886a0392beae96cde761356b0728b1e5ca11ca1a3) |
| `molt-7.3.2-linux-x86_64.tar.gz` | `6c5b5877bfcbe2cc2ed7cae4ecd0b4108d3efbfada92a812eda00b6ff15ac2f5` | [report](https://www.virustotal.com/gui/file/6c5b5877bfcbe2cc2ed7cae4ecd0b4108d3efbfada92a812eda00b6ff15ac2f5) |

**v7.3.1** — the Windows build shows the Defender ML false positive described above; reported to Microsoft.

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-7.3.1-windows-x86_64.exe` | `018f8501c842aa1a79a313de1aba244ca66deee045a3b5c5db2a27f2ee215408` | [report](https://www.virustotal.com/gui/file/018f8501c842aa1a79a313de1aba244ca66deee045a3b5c5db2a27f2ee215408) |
| `molt-7.3.1-linux-x86_64.tar.gz` | `3676014d205bab6a592d4026ed9018dab1db379c7125ad4617be28fb3b388182` | [report](https://www.virustotal.com/gui/file/3676014d205bab6a592d4026ed9018dab1db379c7125ad4617be28fb3b388182) |

**v7.2.1**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-7.2.1-windows-x86_64.exe` | `b1e09bf5211f0affba386b9b46e667c7e9531381a6c51750b3c324d3c8accbce` | [report](https://www.virustotal.com/gui/file/b1e09bf5211f0affba386b9b46e667c7e9531381a6c51750b3c324d3c8accbce) |
| `molt-7.2.1-linux-x86_64.tar.gz` | `37b6d927c563b2da1c546ad595cde38307ffff473ddc57cce976b9e5a36f0573` | [report](https://www.virustotal.com/gui/file/37b6d927c563b2da1c546ad595cde38307ffff473ddc57cce976b9e5a36f0573) |

**v7.1.1**

| File | SHA-256 | VirusTotal |
|---|---|---|
| `molt-7.1.1-windows-x86_64.exe` | `86fd0cda37c0b820e9263278b8199a4f044003f69ba192b55273ace831c301e4` | [report](https://www.virustotal.com/gui/file/86fd0cda37c0b820e9263278b8199a4f044003f69ba192b55273ace831c301e4) |
| `molt-7.1.1-linux-x86_64.tar.gz` | `9c72008f16e5fae282c8c519c20a63090d0e3921c15f22361d4d07d2b4ac7012` | [report](https://www.virustotal.com/gui/file/9c72008f16e5fae282c8c519c20a63090d0e3921c15f22361d4d07d2b4ac7012) |

</details>

## Supported formats

| Format | Freed | Verified before freeing |
|---|---|---|
| **zip** | per entry | CRC32 per entry |
| **7z** (incl. solid) | per solid block, once all its entries are out | CRC32 per entry |
| **rar** (4 & 5, incl. solid) | per entry's packed range | CRC per entry (via unrar) |
| **tar**, **tar.gz/tgz**, **tar.bz2**, **tar.xz**, **tar.zst** | behind the read cursor as the stream is consumed | compression-layer checks only — tar has no per-file CRC |
| bare **.gz / .bz2 / .xz / .zst** | behind the read cursor | compression-layer checks only |

Formats are detected by content, not extension. Notes:

- **Solid archives** (solid rar, multi-entry 7z blocks, all tar streams) decompress front-to-back, which is exactly the access pattern hole punching wants — but partial extraction can't free space, because later entries need the earlier compressed bytes. Molt tells you when that's the case and extracts without freeing.
- **Encrypted archives are supported**: zip (ZipCrypto and AES), 7z (including encrypted headers), and rar. The CLI prompts for the password (or takes `--password`); the GUI shows a password dialog. Nothing is ever freed on a wrong password — entries fail verification before any punching. One limit: for **header-encrypted rar** the entry offsets can't be mapped, so space isn't freed incrementally *during* extraction — but the archive is still consumed (deleted) once every file is safely out, same as any other molt run.
- **Multi-volume rar** archives are not supported.
- Listing a tar stream requires one decompression pass, so opening a huge `.tar.gz` takes a moment before extraction starts.

## How it works

Molt does **not** rewrite the archive (that would need extra space). Instead it uses filesystem *hole punching*: after an entry is extracted and its CRC32 verified, Molt tells the OS to deallocate the blocks backing that entry's compressed bytes inside the archive file.

- **Linux** (ext4, XFS, Btrfs, tmpfs): `fallocate(FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE)`
- **Windows** (NTFS): `FSCTL_SET_SPARSE` + `FSCTL_SET_ZERO_DATA`

The archive's logical size never changes (so the zip reader keeps working), but its physical footprint shrinks entry by entry. When everything is out, the hollow shell is deleted.

Entries are extracted in **on-disk order** (not directory order), so freed space forms a contiguous wave behind the read cursor.

## Safety model

Molt is deliberately destructive — that's the point — but it never frees bytes it hasn't verified:

1. An entry is streamed out to disk in full.
2. The format's checksum must pass (a mismatch aborts *before* any punching of that entry) — CRC32 per entry for zip/7z/rar.
3. Only then is the entry's compressed range punched.

If extraction fails midway, everything already extracted is intact and verified; the remaining entries are still intact inside the (partially hollowed) archive, and Molt can be re-run on it. **Resume is automatic**: entries whose bytes were already punched out are recognized (their byte range in the archive is nothing but holes and zeros — no valid compressed data looks like that) and skipped, the remaining entries are extracted, and if that completes the job the hollow shell is deleted. Works for zip and rar (per entry) and 7z (per solid block); tar streams can't resume. What you *cannot* do is get back the archive as a shareable file. Use `--keep` for a normal non-destructive extraction.

Two format-specific caveats:

- **tar streams** (and bare .gz/.xz/…) carry no per-file checksum, so Molt frees bytes behind the read cursor as files are written out. Files already extracted are always intact, but a corrupt stream is only detected when the decompressor trips over it.
- **Solid archives** interrupted mid-run: entries after the failure point may be undecodable, because decoding them needs earlier (already punched) bytes. Molt only punches solid data when everything is being extracted in one pass.

**Not supported:** FAT32/exFAT (no sparse file support — common on USB sticks and SD cards). Molt's `prepare` step fails cleanly there.

## The app (molt-gui)

Molt ships as **one portable executable** — no installer, no runtime, nothing for the user to build. Double-click it (or right-click a zip → Open with Molt) and you get a 7-Zip-style window:

- Open an archive with **Open archive…** (Ctrl+O), by dropping it onto the window, or "Open with…"
- Contents listed with sizes; tick what you want (the header checkbox selects all or none, clicking a row ticks it)
- Pick where it goes under **Extract to**, and a mode: **Keep archive** (classic extraction) or **Consume archive** (the archive is freed as files come out)
- The main button says what will happen: **Extract**, or an orange **Extract & consume** with a clear "no undo" confirmation
- Live status per file (`Extracting… / ✔ Extracted · freed / ✔ Extracted / ✖ Failed`) and a running "X reclaimed" counter
- When the whole archive has been extracted and verified, the hollow shell is deleted
- **Drag a row into Explorer** to copy that file out without consuming anything
- **Settings → Add "Open with Molt" and "Molt here"** puts Molt in the right-click menu for archives (equivalent to `molt-gui --register`; per-user, no admin needed)
- **"Molt here"** skips the file browser entirely: a small warning dialog, then it just extracts and consumes the archive. No listing, no toggles — the whole point is that it's already decided.
- **Settings → Check for updates** — Molt updates itself. It checks the latest GitHub release, and if there's a newer version, downloads it, **verifies the download's SHA-256 against the hash in the release notes** before touching anything, replaces the running executable in place, and restarts. Because it swaps the exe at the same path, your right-click integration keeps working — no re-register. The check is a single request to GitHub's public API and only happens when you click it; nothing phones home on its own. (Windows only.)

Extraction runs on a background thread; each file is CRC-verified before its bytes are punched, same as the CLI.

Build it with `cargo build --release --features gui` → `molt-gui` (~6 MB). The plain `cargo build --release` gives the 460 KB CLI.

## Usage

```
molt <archive>... [OPTIONS]

  -o, --output <DIR>   Destination (one archive: extract here; several: a
                       subfolder per archive). Default: next to each archive.
  -k, --keep           Normal extraction; archive untouched
  -n, --dry-run        Show the space profile without extracting
  -y, --yes            Skip the confirmation prompt (never blocks on input)
  -p, --password <PW>  Password for encrypted zip/7z/rar (prompted if omitted)
```

Give it several archives (`molt a.zip b.7z c.rar`) and it molts them one after another with a single confirmation, then prints a summary. A password that works is tried on the next archive too.

## Building

```
cargo build --release                  # CLI (Linux/macOS/Windows)
cargo build --release --features gui   # + the GUI (Windows-focused)
cargo test --release                   # round-trip tests for the backends
```

Needs a C/C++ compiler for the bundled unrar, liblzma, and zstd (MSVC on Windows, gcc/g++ on Linux). CI builds and tests every push on Linux and Windows; pushing a `v*` tag builds and publishes release binaries automatically.

## Roadmap

- [x] **RAR / 7z support** — plus tar.gz/bz2/xz/zst and bare compressed files; solid archives decompress front-to-back, which is exactly the access pattern hole punching wants
- [x] **Intra-entry punching** — stream formats (tar.*, bare .gz/…) punch behind the read cursor as the stream is consumed
- [x] **Drag files OUT of the window** into Explorer — drag any row; the file is extracted to a temp copy and handed to OLE as a normal file drag (archive untouched)
- [x] **Resume support** — a partially hollowed archive is detected on re-run: already-freed entries are skipped, the rest are extracted, and the shell is deleted once everything is out (zip/rar per entry, 7z per block)
- [x] **Shell integration** — `molt-gui --register` (or the ⚙ menu) adds "Open with Molt" and "Molt here" to the Explorer right-click menu for all supported archive types; per-user registry only, `--unregister` removes it

## Versioning

`major.minor.hotfix` — e.g. **7.1.1**:

- **major**: big feature drops, redesigns
- **minor**: small features and tweaks
- **hotfix**: bug fixes only (starts at 1)

Release tags match `Cargo.toml`'s version exactly (`v7.1.1`).

## Name

An animal molts by shedding its shell as the new form emerges. Same thing here: the files emerge, the archive shell disappears behind them.

## License

MIT — see [LICENSE](LICENSE).
