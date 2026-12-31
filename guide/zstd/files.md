<!-- title: Compress a large file with zstd in Rust, piece by piece -->
<!-- description: Compress and restore files of any size with zstd in Rust through Read and Write, in a small memory, and never leave a half-restored file behind. -->
# Compress files

The file goes through piece by piece. The memory depends on the [level](levels.md), not on the size of the file.

**No limit here:** `copy_decode` writes all that the file holds. If a stranger made it, a small file can fill your disk: see [Open data from a stranger](strangers.md).

```rust
use std::error::Error;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use bitcoin2050_zstd::CompressionLevel;
use bitcoin2050_zstd::stream::{copy_decode, copy_encode};

fn pack(source: &Path, packed: &Path) -> io::Result<()> {
    let file = File::create(packed)?;
    copy_encode(File::open(source)?, &file, CompressionLevel::DEFAULT)?;
    file.sync_all()
}

/// Writes under another name first: what is wrong at the end of the file shows only once the rest
/// is written.
fn restore(packed: &Path, restored: &Path) -> io::Result<()> {
    let unfinished = unfinished_name(restored);
    let packed = File::open(packed)?;
    let file = File::create_new(&unfinished)?;
    if let Err(error) = copy_decode(packed, &file).and_then(|()| file.sync_all()) {
        fs::remove_file(&unfinished)?;
        return Err(error);
    }
    fs::rename(&unfinished, restored)
}

/// `notes.txt` becomes `notes.txt.unfinished`.
fn unfinished_name(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".unfinished");
    PathBuf::from(name)
}

fn main() -> Result<(), Box<dyn Error>> {
    let directory = std::env::temp_dir().join(format!("zstd-files-{}", std::process::id()));
    fs::create_dir_all(&directory)?;
    let [notes, packed, restored] =
        ["notes.txt", "notes.txt.zst", "restored.txt"].map(|name| directory.join(name));
    fs::write(&notes, "a line that comes back\n".repeat(10_000))?;

    pack(&notes, &packed)?;
    restore(&packed, &restored)?;
    assert_eq!(fs::read(&restored)?, fs::read(&notes)?);

    // The end of the file is lost: nothing gets the name of a restored file.
    let cut = fs::read(&packed)?.len() as u64 - 1;
    File::options().write(true).open(&packed)?.set_len(cut)?;
    fs::remove_file(&restored)?;
    assert!(restore(&packed, &restored).is_err());
    assert!(!restored.exists());
    fs::remove_dir_all(&directory)?;
    Ok(())
}
```

`create_new` never writes over a file that exists. If the program was killed in the middle, the next call says that the unfinished file is there: delete it, and start again. `rename`, at the end, takes the place of a file that already has the name of the restored one.

The result is an ordinary `.zst` file: `zstd -d` opens it, and `zstd -t` checks it.

To write the content yourself, piece by piece, take `stream::write::Encoder`. **Call `finish` at the end**: without it the last bytes are missing, and the file cannot be opened whole.

## When you cannot call `finish`

Some code takes a writer and drops it once done: a logger, a library that exports a table. Say who receives the end:

```rust
use std::io::{self, Write};
use std::sync::mpsc::channel;

use bitcoin2050_zstd::CompressionLevel;
use bitcoin2050_zstd::stream::{decode_all, write::Encoder};

/// Takes any writer, and never says when it is done.
fn export(mut table: Box<dyn Write>) -> io::Result<()> {
    writeln!(table, "height,time")?;
    writeln!(table, "0,1231006505")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (send_end, end) = channel();
    let encoder = Encoder::new(Vec::new(), CompressionLevel::DEFAULT);
    // Called by the drop, with the destination or the error.
    let report = move |result| drop(send_end.send(result));
    export(Box::new(encoder.on_finish(report)))?;

    let packed = end.recv()??;
    assert_eq!(decode_all(packed.as_slice())?, b"height,time\n0,1231006505\n");
    Ok(())
}
```

A full disk is told to the function, not lost in the drop. If the thread panics, the file is left without its end, and the function gets an error: half a table must not pass for a whole one.

## Read a compressed file line by line

`stream::read::Decoder` is a `BufRead`. Read from it as from a file:

```rust
use std::error::Error;
use std::io::{self, BufRead, Read};

use bitcoin2050_zstd::CompressionLevel;
use bitcoin2050_zstd::stream::{encode_all, read::Decoder, refusal_of};

/// How many lines of a compressed log hold `word`.
fn count(log: impl Read, word: &str) -> io::Result<usize> {
    let mut found = 0;
    for line in Decoder::new(log).lines() {
        if line?.contains(word) {
            found += 1;
        }
    }
    Ok(found)
}

fn main() -> Result<(), Box<dyn Error>> {
    let log = "started\nwarning: low disk\nstopped\n".repeat(100);
    let packed = encode_all(log.as_bytes(), CompressionLevel::DEFAULT)?;
    assert_eq!(count(packed.as_slice(), "warning")?, 100);

    // This file was never compressed: the error of the decoder is inside that of the reader.
    let Err(error) = count("plain text".as_bytes(), "warning") else {
        return Err("a plain text was read as zstd".into());
    };
    assert!(refusal_of(&error).is_some());
    Ok(())
}
```

**You get the lines before the error.** A damaged file gives its first lines, and maybe wrong ones, before the checksum at its end says no. Act only once the reader has reached the end.

## Say the size, if you know it

`set_pledged_source_size` of the `Encoder`, before the first byte, writes the size of the content at the start. Whoever opens the file can then refuse it before doing any work. If you then give more or fewer bytes, you get a `PledgeError`.
