<!-- title: Which zstd level to choose, and how much memory it takes -->
<!-- description: What the zstd levels change, from -5 to 22: the time to compress, the size, and the memory needed on both sides, with a program to try them on your data. -->
# Choose a level

Levels go from 1, fast, to 22, small. 3 is the usual choice. Below 0 it gets faster still, and packs less. 0 is another name for 3.

The level costs whoever compresses. Whoever opens spends about the same time from 1 to 22, and less below 0, but not the same memory. Try the levels on your own data:

```rust
use bitcoin2050_zstd::{CompressionLevel, EncoderOptions, LevelOutOfRange, compress};

fn sizes_by_level(data: &[u8], levels: &[i32]) -> Result<Vec<(i32, usize)>, LevelOutOfRange> {
    let mut sizes = Vec::new();
    for &level in levels {
        let options = EncoderOptions::new(CompressionLevel::new(level)?);
        sizes.push((level, compress(data, &options).len()));
    }
    Ok(sizes)
}

fn main() -> Result<(), LevelOutOfRange> {
    let log: String = (0..20_000).map(|line| format!("line {line} of the log\n")).collect();
    for (level, size) in sizes_by_level(log.as_bytes(), &[-5, 1, 3, 9, 19])? {
        println!("level {level}: {size} bytes");
    }
    // A level that does not exist is refused, not replaced by the nearest one.
    assert_eq!(sizes_by_level(log.as_bytes(), &[23]), Err(LevelOutOfRange { level: 23 }));
    Ok(())
}
```

Where the lines or the rows differ by a number alone, a numbered log or a column of timestamps, the strong levels find what the others miss. The 20,000 lines above take 8,227 bytes at level 12, and 6,342 at level 19.

## The memory of who opens it

To repeat something, a reader needs what came before. How far back it may have to look is the window, and a reader that takes the file piece by piece keeps that much in memory. On a file larger than the window:

| Level | Window |
| --- | ---: |
| below 0, 1 and 2 | 512 KiB |
| 3 to 8 | 2 MiB |
| 9 to 16 | 4 MiB |
| 17 to 19 | 8 MiB |
| 20 | 32 MiB |
| 21 | 64 MiB |
| 22 | 128 MiB |

Take 20 and above only if every reader has the room.

Whoever compresses a stream holds at least twice the window, and tables to search in. On a text log, the whole program took about 9 MB at level 3, 17 MB at level 9, 51 MB at level 16, 110 MB at level 19 and 950 MB at level 22.

## Bound the window yourself

If the reader is small, say how far back it may look, whatever the level:

```rust
use std::error::Error;

use bitcoin2050_zstd::frame_info::{FrameHead, frame_head};
use bitcoin2050_zstd::{
    CompressionLevel, CompressionParameter, CompressionParameters, compress_with_parameters,
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut parameters = CompressionParameters::new(CompressionLevel::new(19)?);
    // 2 to the power of 18: 256 KiB.
    parameters.set(CompressionParameter::WindowLog(Some(18)))?;

    let packed = compress_with_parameters(&vec![7; 5_000_000], &parameters);
    let FrameHead::Zstandard(head) = frame_head(&packed)? else {
        return Err("a compressed frame was expected".into());
    };
    assert_eq!(head.window_size_bytes, 256 * 1024);
    Ok(())
}
```

The other settings of the C library are there too: the tables, the depth of the search, the shortest match, the strategy. A value out of its range is an error, and changes nothing. The levels are a good choice of all of them: change one only if you measure it.

## Bitcoin blocks

`CompressionParameters::for_bitcoin_blocks()` is level 1 with two settings chosen on them. For a smaller block, take [`block-codec`](../block-codec/README.md), which removes what a general compressor cannot see.
