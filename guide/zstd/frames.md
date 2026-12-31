<!-- title: Read a zstd frame header in Rust: size, window, checksum -->
<!-- description: Know the content size, window, dictionary and checksum of zstd data in Rust without opening it, find each frame of a file, and add notes that readers skip. -->
# Read what a frame says

A `.zst` file is one frame, or several one after the other. Each can say how large its content is, before you open anything:

**Not checked here:** the content. A frame can announce any size, and be damaged further on. Use these numbers to plan, and [limits](strangers.md) to be safe.

```rust
use bitcoin2050_zstd::frame_info::{
    ContentSize, FrameHead, decompressed_size, frame_compressed_size, frame_head,
};
use bitcoin2050_zstd::{DecodeError, EncoderOptions, compress};

/// The head of each frame in `file`, with the bytes that the frame takes.
fn frames_of(mut file: &[u8]) -> Result<Vec<(FrameHead, usize)>, DecodeError> {
    let mut frames = Vec::new();
    while !file.is_empty() {
        let size = frame_compressed_size(file)?;
        frames.push((frame_head(file)?, size));
        file = file.get(size..).unwrap_or_default();
    }
    Ok(frames)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = EncoderOptions::default();
    let first = compress(&[1; 1_000], &options);
    let second = compress(&[2; 5_000], &options);
    let file = [first.as_slice(), second.as_slice()].concat();

    let frames = frames_of(&file)?;
    let sizes: Vec<usize> = frames.iter().map(|(_, size)| *size).collect();
    assert_eq!(sizes, [first.len(), second.len()]);
    for (head, size) in frames {
        if let FrameHead::Zstandard(header) = head {
            println!("{size} bytes give {:?}", header.content_size);
            assert!(header.has_checksum);
        }
    }
    assert_eq!(decompressed_size(&file)?, ContentSize::Known(6_000));
    Ok(())
}
```

A size may be missing: `ContentSize::Unknown`. This is usual for what was compressed from a pipe or a stream. `has_checksum` tells whether damage would be seen.

## One frame for each record

Frames do not depend on each other. If you compress each record alone and keep where it starts, you can open one without the others, and add some at the end. Together they are still a file that `zstd -d` opens. If the records are small, add a [dictionary](dictionaries.md).

## A frame inside something else

A format of your own may hold a frame, then other bytes. Read the frame alone, and learn where it ends:

```rust
use std::io::Read;

use bitcoin2050_zstd::stream::read::Decoder;
use bitcoin2050_zstd::{EncoderOptions, compress};

fn main() -> std::io::Result<()> {
    let mut record = compress(b"the header", &EncoderOptions::default());
    record.extend_from_slice(b"what is not compressed");

    let mut header = Vec::new();
    let mut decoder = Decoder::new(record.as_slice()).single_frame();
    decoder.read_to_end(&mut header)?;
    assert_eq!(header, b"the header");
    // The source is given back right after the frame.
    assert_eq!(decoder.finish(), b"what is not compressed");
    Ok(())
}
```

For bytes in memory, `Decoder::decompress_first_frame_into` does it in one call, and returns how many bytes the frame took.

## A note that readers skip

A skippable frame holds what you like, and the format tells every reader to pass over it. Put your index there, or a version:

```rust
use bitcoin2050_zstd::frame_info::{
    SkippableVariant, read_skippable_frame, write_skippable_frame,
};
use bitcoin2050_zstd::{DecoderLimits, EncoderOptions, compress, decompress};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let note = write_skippable_frame(SkippableVariant::new(0)?, b"index: 0 512 1024")?;
    let file = [note, compress(b"the content", &EncoderOptions::default())].concat();

    assert_eq!(read_skippable_frame(&file)?.user_data, b"index: 0 512 1024");
    let limits = DecoderLimits::for_output(1 << 20);
    assert_eq!(decompress(&file, &limits, None)?, b"the content");
    Ok(())
}
```

A skippable frame has no checksum. If a wrong note would do harm, put one in it.
