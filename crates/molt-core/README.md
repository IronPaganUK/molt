# molt-core

The extraction engine behind [Molt](https://github.com/IronPaganUK/molt).
It unpacks an archive and gives the archive's disk space back as each file
comes out, so extracting a 100 GB archive needs room for the archive plus
roughly one file, not another 100 GB.

Formats: zip (including zip64 and encrypted entries), 7z, rar, tar,
tar.gz / .bz2 / .xz / .zst, and bare gz / bz2 / xz / zst files.

```rust
use molt_core::{open, Existing, ExtractOptions};
use std::path::Path;

let archive = Path::new("game.zip");
let mut backend = open(archive)?;
let summary = backend.extract(
    &ExtractOptions {
        out_dir: Path::new("game"),
        selected: None,
        molt: true,
        existing: Existing::Skip,
    },
    &mut |_event| {},
)?;
drop(backend);
if summary.all_out {
    std::fs::remove_file(archive)?; // only an empty shell is left
}
```

Where the format has checksums (zip, 7z, rar), an entry's bytes are only
freed after it has been extracted and verified. Space is freed with hole
punching: `fallocate` on Linux, sparse files on Windows (NTFS).

molt-core is versioned separately from the Molt app. Hotfix releases never
break the API.

MIT licensed.
