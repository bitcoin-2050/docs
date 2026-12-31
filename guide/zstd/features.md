<!-- title: zstd in Rust without std: no_std, or the decompressor alone -->
<!-- description: Cargo features of bitcoin2050-zstd: take the decompressor or the compressor alone, or build without the standard library, for a kernel or an embedded system. -->
# Take only what you use

Everything is there unless you say otherwise. Three features leave parts of it out:

| Feature | Without it |
| --- | --- |
| `compress` | the crate only opens frames: no compressor to build, nor to review |
| `decompress` | it only writes them |
| `std` | no reader, no writer and no thread: `alloc` is enough |

What a frame says of itself is always there, in `frame_info`.

## Open only

```toml
[dependencies]
bitcoin2050-zstd = { version = "1", default-features = false, features = ["decompress", "std"] }
```

## Without the standard library

```toml
[dependencies]
bitcoin2050-zstd = { version = "1", default-features = false, features = ["compress", "decompress"] }
```

Every level is there, the dictionaries and the long distances too, and the frames are the same to the byte. In place of readers and writers, `stream::slices` takes the bytes that you have and fills the room that you give:

```rust
use bitcoin2050_zstd::stream::slices::{Completion, Decoder, Encoder};
use bitcoin2050_zstd::CompressionLevel;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut packed = [0; 128];
    let mut encoder = Encoder::new(CompressionLevel::DEFAULT);
    let taken = encoder.run(b"temperature 21.5", &mut packed)?;
    let room = packed.get_mut(taken.bytes_written..).unwrap_or_default();
    let end = encoder.finish(room)?;
    // Not complete: the room was too small, call it again.
    assert_eq!(end.completion, Completion::Complete);
    let packed_bytes = taken.bytes_written + end.bytes_written;

    let frame = packed.get(..packed_bytes).unwrap_or_default();
    let mut opened = [0; 128];
    let given = Decoder::new().run(frame, &mut opened)?;
    assert_eq!(&opened[..given.bytes_written], b"temperature 21.5");
    Ok(())
}
```

Its errors are `EncodeError` and `DecodeError`, with nothing of `std::io`. The memory is that of the [level](levels.md): 1 and those below take the least, with a window of 512 KiB. Without the standard library the crate counts on one thread: an encoder, a decoder and a dictionary stay with the thread that made them.
