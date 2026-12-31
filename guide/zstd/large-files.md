<!-- title: Compress large files with zstd in Rust: threads, long distances -->
<!-- description: Compress large files with zstd in Rust on several threads, and find what repeats a hundred megabytes apart, as zstd -T0 and zstd --long do. No C library. -->
# Compress a large file faster, or smaller

Two settings do little for a small file, and a lot for a large one: several threads, and long distances. Use one, or both.

## On several threads

The content is cut into pieces, and each thread compresses one at a time:

```rust
use std::error::Error;
use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::thread::available_parallelism;

use bitcoin2050_zstd::stream::{copy_decode, write::Encoder};
use bitcoin2050_zstd::{CompressionLevel, CompressionParameter, CompressionParameters};

fn pack_on_all_threads(source: &Path, packed: &Path) -> Result<(), Box<dyn Error>> {
    let mut parameters = CompressionParameters::new(CompressionLevel::DEFAULT);
    parameters.set(CompressionParameter::Threads(available_parallelism().ok()))?;
    let mut encoder = Encoder::with_parameters(File::create(packed)?, &parameters);
    io::copy(&mut File::open(source)?, &mut encoder)?;
    encoder.finish()?.sync_all()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let directory = std::env::temp_dir().join(format!("zstd-large-{}", std::process::id()));
    fs::create_dir_all(&directory)?;
    let [log, packed] = ["log.txt", "log.txt.zst"].map(|name| directory.join(name));
    let lines: String = (0..500_000).map(|line| format!("line {line} of the log\n")).collect();
    fs::write(&log, &lines)?;

    pack_on_all_threads(&log, &packed)?;

    let mut restored = Vec::new();
    copy_decode(File::open(&packed)?, &mut restored)?;
    assert_eq!(restored, lines.as_bytes());
    fs::remove_dir_all(&directory)?;
    Ok(())
}
```

The file is an ordinary one, and the same to the byte with two threads or with twenty. A little is lost at each cut: 0.3 % of the size at most on the Silesia corpus, at levels 1, 3, 6, 9 and 19.

- **A small file stays on one thread.** A piece is 2 MB at level 1, 4 MB at level 3, 8 MB at level 9 and 16 MB at level 19: with one piece, there is nothing to share.
- **The memory follows the threads.** A stream holds two pieces more than it has threads, and what they become. At level 19 with ten threads, count twelve times 16 MB.
- Opening a file takes one thread, however it was made.

`compress_with_parameters` takes the same setting, for bytes in memory.

## At long distances

Three versions of a source tree in one archive say nearly the same thing three times, fifty megabytes apart. A level looks a few megabytes back, and misses it. Ask for more:

```rust
use std::error::Error;

use bitcoin2050_zstd::parameters::DEFAULT_LONG_DISTANCE_WINDOW_LOG;
use bitcoin2050_zstd::{
    CompressionLevel, CompressionParameter, CompressionParameters, compress_with_parameters,
};

fn main() -> Result<(), Box<dyn Error>> {
    // Numbers that have nothing in common, then the same ones twice again.
    let numbers = (0..150_000_u64).map(|line| line.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let version: String = numbers.map(|number| format!("{number}\n")).collect();
    let archive = version.repeat(3);

    let mut parameters = CompressionParameters::new(CompressionLevel::FASTEST);
    let near = compress_with_parameters(archive.as_bytes(), &parameters);
    // 2 to the power of 27: 128 MiB back.
    let window = Some(DEFAULT_LONG_DISTANCE_WINDOW_LOG);
    parameters.set(CompressionParameter::LongDistance(window))?;
    let far = compress_with_parameters(archive.as_bytes(), &parameters);

    println!("{} bytes, then {}", near.len(), far.len());
    assert!(far.len() < near.len() / 2);
    Ok(())
}
```

**Whoever opens the file pays for it in memory**: it keeps as much of the content as the distance, 128 MB here. This is `zstd --long`, and `zstd -d` opens the result. Ask for more, up to 2 GB, and the reader must accept it first, with `WindowLogMax` here or `--long=31` for the program: otherwise the file is refused.

On a content that does not repeat, long distances win nothing and cost some time.

## Against an older version

When the reader already has the version before, send only what changed:

```rust
use bitcoin2050_zstd::{
    CompressionLevel, CompressionParameters, DecoderLimits, compress_against, decompress_against,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Numbers that have nothing in common: alone, they hardly shrink.
    let numbers = (0..150_000_u64).map(|line| line.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let older: String = numbers.map(|number| format!("{number}\n")).collect();
    let newer = older.replacen("\n", "\na line added\n", 5);

    let parameters = CompressionParameters::new(CompressionLevel::DEFAULT);
    let patch = compress_against(newer.as_bytes(), older.as_bytes(), &parameters);
    println!("{} bytes for {} of content", patch.len(), newer.len());

    let limits = DecoderLimits::for_output(10_000_000);
    let opened = decompress_against(&patch, older.as_bytes(), &limits)?;
    assert_eq!(opened, newer.as_bytes());
    Ok(())
}
```

What moved is found wherever it went, if it is long enough: some tens of bytes. This is `zstd --patch-from`: the program opens the result with `zstd -d --patch-from=<older>`, and this crate opens those of the program.

- **Keep the older version.** The frame cannot be opened without it, and does not say which one it needs. With another, you get an error: the checksum does not match. So do not leave the checksum out here.
- Both versions are in memory, on both sides.
- Past 128 MB of content, the reader must accept the window first, as above.
