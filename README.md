# Molt

**Extract archives without doubling your disk usage.**

Normally, unpacking a 100 GB game needs about 200 GB free: room for the archive and room for everything inside it. Molt frees up the archive as it goes. As soon as a file has been extracted and checked, the space it took up inside the archive is given back, so at its peak Molt only needs room for the archive plus one file.

<p align="center"><img src="docs/images/overview.png" alt="Molt with a game backup open: eight files listed with their sizes, the destination folder, and the Keep archive / Consume archive switch" width="880"></p>

```
$ molt game-backup.zip

Molt will CONSUME this archive as it extracts (no undo).
Entries are verified before their bytes are freed, where the
format carries a checksum.
Proceed? [y/N] y
archive     : game-backup.zip (zip, 1.4 GiB)
extracted   : 1.8 GiB total
[   1/8] Game.exe  (37.1 MiB freed)
[   2/8] Data/levels/act1.pak  (278.6 MiB freed)
...
[   8/8] Saves/slot1.sav  (1.4 GiB freed)
done in 7.9s — 1.8 GiB extracted, 1.4 GiB freed, archive consumed.
```

## What it looks like

Each file turns green once it's been checked and its space handed back, and the "reclaimed" counter goes up as it goes. When the last file is out, the archive is deleted.

<p align="center"><img src="docs/images/molt.png" alt="Clicking Extract & consume, confirming, then each file in the list turning to Extracted · freed while the progress bar fills and the reclaimed counter climbs to 1.4 GiB" width="880"></p>

| Confirm before consuming | Done |
|---|---|
| <img src="docs/images/confirm.png" alt="The Consume this archive? confirmation, warning there's no undo"> | <img src="docs/images/done.png" alt="Every file extracted and freed, 1.4 GiB reclaimed"> |
| **Molt here, from the right-click menu** | **Start screen** |
| <img src="docs/images/molt-here.png" alt="The small Molt here dialog: 24 files will be extracted to the folder next to the archive"> | <img src="docs/images/empty.png" alt="Molt's start screen: drop an archive here, or open one"> |

<sub>The screenshots use demo archives.</sub>

## Download

From the [latest release](../../releases/latest):

- **Windows:** `molt-<version>-windows-x86_64.exe`. This is the Molt app, a single file that runs without installing. Windows SmartScreen may warn you the first time because the file isn't signed yet; click **More info**, then **Run anyway**.
- **Linux:** `molt-<version>-linux-x86_64.tar.gz`, the command-line version.

There's no ready-made Windows command-line build. If you want one, build it with `cargo build --release`.

Every release is built by GitHub Actions when a version tag is pushed, and the release notes list each file's SHA-256.

### Checksums & VirusTotal

To check a download, run `Get-FileHash <file>` on Windows or `sha256sum <file>` on Linux and compare the result with the hash in the release notes. Each file's VirusTotal report is at `virustotal.com/gui/file/<sha-256>`.

> **Antivirus warnings.** Microsoft Defender sometimes flags the Windows build as `Trojan:Win32/Wacatac.B!ml` or a similar `!ml` result. It's a false positive. Molt clears out parts of a file and then deletes it, which looks suspicious to an automated guess, and the exe isn't signed yet, which doesn't help. Only Defender's machine-learning check flags it; the normal signature scans don't. Every release is built in public by GitHub Actions from this code, and the SHA-256 lets you check that your download is that exact build. If you'd rather be sure, build it yourself with `cargo build --release -p molt-gui` and compare. I report each one to Microsoft, and code signing, which should stop it, is planned.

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

**v7.3.1** (Defender flags this Windows build, see above. Reported to Microsoft.)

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

| Format | Space freed | Checked before freeing |
|---|---|---|
| **zip** | after each file | CRC32 for each file |
| **7z** (including solid) | after each solid block, once all its files are out | CRC32 for each file |
| **rar** (4 and 5, including solid) | after each file | CRC for each file (checked by unrar) |
| **tar**, **tar.gz/tgz**, **tar.bz2**, **tar.xz**, **tar.zst** | as the stream is read | only the compression format's own checks, as tar has no per-file checksum |
| plain **.gz / .bz2 / .xz / .zst** | as the stream is read | only the compression format's own checks |

Formats are recognised by their contents, not their file extension. A few things to know:

- **Solid archives** (solid rar, 7z blocks holding several files, and all tar streams) have to be unpacked from start to finish. That suits Molt fine, but if you only pick some of the files, no space can be freed, because the later files depend on the earlier compressed data. Molt tells you when that happens and extracts without freeing anything.
- **Password-protected archives work**: zip (ZipCrypto and AES), 7z (including encrypted file lists) and rar. The command line asks for the password (or takes `--password`), and the app shows a password box. A wrong password never frees anything, because the files fail their check first. One exception: in a rar archive whose file list is encrypted, Molt can't tell where each file sits, so it can't free space as it goes. It still deletes the archive once every file is safely out.
- **Multi-part rar** archives aren't supported.
- Listing a tar stream means decompressing it once, so a big `.tar.gz` takes a moment to open.

## How it works

Molt doesn't rewrite the archive, since that would need extra space. It uses a file system feature called *hole punching*: once a file has been extracted and its checksum matches, Molt asks the operating system to release the disk space behind that file's compressed data inside the archive.

- **Linux** (ext4, XFS, Btrfs, tmpfs): `fallocate(FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE)`
- **Windows** (NTFS): `FSCTL_SET_SPARSE` + `FSCTL_SET_ZERO_DATA`

The archive keeps its size on paper, so it can still be read, but the space it really takes up shrinks with each file. When everything is out, the empty archive is deleted.

Files are extracted in the order they're stored on disk rather than the order they're listed in, so the freed space builds up from the start of the archive.

## Safety

Molt deletes your archive, that's what it's for, but it never frees anything it hasn't checked first:

1. A file is written out to disk in full.
2. Its checksum has to match (CRC32 for each file in zip, 7z and rar). If it doesn't, nothing is freed for that file.
3. Only then is that file's compressed data released.

If something goes wrong halfway, everything already extracted is complete and checked, and the rest is still inside the part-emptied archive. Run Molt on it again: it spots the files that were already freed (their part of the archive is nothing but empty space), skips them, extracts the rest, and deletes the archive once it's done. This works for zip and rar (per file) and 7z (per solid block), but not for tar streams. What you can't get back is the original archive as a file to share. Use `--keep` if you want a normal extraction that leaves the archive alone.

Two things to watch for:

- **tar streams** (and plain .gz/.xz/…) don't have a checksum for each file, so Molt frees space behind what it has read so far. Files already extracted are always complete, but a corrupt stream is only noticed when the decompressor reaches the bad part.
- **Solid archives** that stop partway: files after the failure point may not be recoverable, because decoding them needs earlier data that's already been freed. That's why Molt only frees solid data when it's extracting everything in one go.

**Not supported:** FAT32 and exFAT drives, which are common on USB sticks and SD cards, because they can't free part of a file. Molt stops with an error before it starts.

## The app (molt-gui)

On Windows, Molt is a single exe with no installer and nothing else to download. Open it, or right-click an archive and choose **Open with Molt**:

- Open an archive with **Open archive…** (Ctrl+O), by dropping it on the window, or with "Open with…".
- See what's inside and untick anything you don't want. The checkbox at the top ticks or unticks everything, and clicking a row ticks it.
- Choose where the files go under **Extract to**, and pick **Keep archive** (a normal extraction) or **Consume archive** (the archive is freed as the files come out).
- The main button tells you what will happen: **Extract**, or an orange **Extract & consume**, which asks you to confirm first because there's no undo.
- Each file shows how it's getting on (`Extracting… / ✔ Extracted · freed / ✔ Extracted / ✖ Failed`), and a counter shows how much space you've got back.
- Once everything has been extracted and checked, the empty archive is deleted.
- **Drag a file into Explorer** to copy it out without consuming anything.
- **Settings → Add "Open with Molt" and "Molt here"** adds Molt to the right-click menu for archives (the same as running `molt-gui --register`). It's only for your user account and doesn't need admin rights.
- **Molt here** skips the file list: a small confirmation box, then it extracts and consumes the archive.
- **Settings → Check for updates** updates Molt for you. It looks at the latest GitHub release, and if there's a newer version it downloads it, checks its SHA-256 against the one in the release notes, swaps it in and restarts. The exe stays in the same place, so the right-click menu keeps working. It only checks when you click it and doesn't send anything anywhere else. (Windows only.)

Extraction runs in the background, and every file is checked before its space is freed, the same as on the command line.

To build it yourself, `cargo build --release -p molt-gui` gives you `molt-gui` (about 6 MB). Plain `cargo build --release` gives the 460 KB command-line tool.

## Usage

```
molt <archive>... [OPTIONS]

  -o, --output <DIR>   Destination (one archive: extract here; several: a
                       subfolder per archive). Default: next to each archive.
  -k, --keep           Normal extraction; archive untouched
  -n, --dry-run        Show the space profile without extracting
  -y, --yes            Skip the confirmation prompt (never blocks on input)
  -p, --password <PW>  Password for encrypted zip/7z/rar (prompted if omitted)
  -e, --existing <WHAT>
                       Files already in the destination: skip, replace, or
                       new (extract into a new folder). Default: ask, or
                       skip when it can't ask (-y or no terminal)
```

You can give it several archives at once (`molt a.zip b.7z c.rar`). It asks once, molts them one after another and prints a summary at the end. If a password works for one archive, it's tried on the next one too.

## Building

```
cargo build --release                  # CLI (Linux/macOS/Windows)
cargo build --release -p molt-gui      # the GUI (Windows-focused)
cargo test --release                   # round-trip tests for the backends
```

You'll need a C/C++ compiler for the bundled unrar, liblzma and zstd (MSVC on Windows, gcc/g++ on Linux). Every push is built and tested on Linux and Windows, and pushing a version tag builds and publishes a release.

The code is split into three crates:

- `crates/molt-core`: the extraction engine (formats, freeing space, events). No GUI dependencies.
- `crates/molt`: the command-line tool.
- `crates/molt-gui`: the Windows app.

There's also a slow test that builds and molts a real 4.5 GiB zip64 archive. It needs about 10 GB free, so it only runs when asked: `cargo test --release -- --ignored zip64_over_4gib`.

## Using molt-core in your own code

If you only want the extraction engine, depend on `molt-core`. It pulls in none of the GUI. It has its own version number, separate from the app, and hotfix releases never break its API.

```toml
[dependencies]
molt-core = { git = "https://github.com/IronPaganUK/molt", tag = "molt-core-v1.1.1" }
```

See [crates/molt-core/README.md](crates/molt-core/README.md) for an example.

## Roadmap

- [x] **RAR and 7z**, plus tar.gz/bz2/xz/zst and plain compressed files
- [x] **Freeing space inside streams**: tar and plain .gz/… files are freed as they're read
- [x] **Drag files out** of the window into Explorer (the archive is left alone)
- [x] **Resume**: run Molt again on a part-emptied archive and it carries on where it stopped
- [x] **Right-click menu**: "Open with Molt" and "Molt here" for all supported archive types, added from Settings or with `molt-gui --register` (`--unregister` removes them)

## Versioning

`major.minor.hotfix`, for example **9.2.1**:

- **major**: big new features or redesigns
- **minor**: small features and tweaks
- **hotfix**: bug fixes only

Each part starts at 1. Release tags match the version in `Cargo.toml` exactly (`v9.2.1`).

## Name

Animals molt by shedding their old skin or shell as they grow. Molt does the same to an archive: the files come out, and the shell they came in disappears behind them.

## License

MIT. See [LICENSE](LICENSE).
