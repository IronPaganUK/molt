//! The Molt extraction engine: unpack an archive while giving its disk
//! space back as each file comes out, so extracting needs room for the
//! archive plus roughly one file instead of the archive plus everything.
//!
//! Supported: zip (including zip64 and encrypted entries), 7z, rar, tar,
//! tar.gz / .bz2 / .xz / .zst, and bare gz / bz2 / xz / zst files.
//!
//! # How it fits together
//!
//! 1. [`open`] (or [`open_with_password`]) looks at the file's magic bytes
//!    and returns a [`Backend`] for that format.
//! 2. [`Backend::entries`] lists what's inside.
//! 3. `extract` on a `dyn Backend` unpacks the selected entries described
//!    by an [`ExtractOptions`], calling you back with an [`Event`] as each
//!    one starts, finishes, gets skipped or fails, and whenever archive
//!    bytes are freed.
//! 4. The returned [`Summary`] says how it went. When
//!    [`Summary::all_out`] is true, everything is out and verified, and
//!    the archive is now an empty shell: **deleting it is up to you**.
//!
//! With [`ExtractOptions::molt`] off, the archive is left exactly as it
//! was and extraction works like any other unpacker.
//!
//! # Example
//!
//! ```no_run
//! use molt_core::{open, Event, Existing, ExtractOptions};
//! use std::path::Path;
//!
//! # fn main() -> std::io::Result<()> {
//! let archive = Path::new("game.zip");
//! let mut backend = open(archive)?;
//! if backend.needs_password() {
//!     // Ask for one and call open_with_password instead.
//! }
//! let summary = backend.extract(
//!     &ExtractOptions {
//!         out_dir: Path::new("game"),
//!         selected: None,          // everything
//!         molt: true,              // free the archive's space as we go
//!         existing: Existing::Skip, // never overwrite files already there
//!     },
//!     &mut |event| match event {
//!         Event::Done { index } => println!("done: entry {index}"),
//!         Event::Error { index, message } => eprintln!("entry {index}: {message}"),
//!         _ => {}
//!     },
//! )?;
//! drop(backend); // close the archive before deleting it
//! if summary.all_out {
//!     std::fs::remove_file(archive)?;
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Safety of the data
//!
//! Where the format carries a checksum (zip, 7z, rar), an entry's bytes
//! are only freed after it has been extracted and verified. Solid 7z and
//! rar archives, and the tar-style stream formats, can only be freed when
//! everything is being extracted, and a skipped or failed entry stops any
//! further freeing. See [`formats`] for the details per format.
//!
//! # Versioning
//!
//! molt-core has its own version, separate from the Molt app. Hotfix
//! releases never break the API.

pub mod formats;
pub mod punch;
pub mod util;

pub use formats::{
    is_password_error, open, open_with_password, Backend, EntryInfo, Event, Existing,
    ExtractOptions, PasswordError, Summary,
};

/// This crate's version (molt-core, not the Molt app).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
