<!-- title: Compress and decompress bytes with zstd in Rust -->
<!-- description: Compress a byte slice with zstd in Rust and open it again: the checksum at its end, the size limit to give, and how to reuse the memory between calls. -->
# Compress bytes in memory

One call makes a document smaller, another gives it back:

```rust
use bitcoin2050_zstd::{DecodeError, DecoderLimits, EncoderOptions, compress, decompress};

/// None of our documents is larger. Without a limit, a few bytes could ask for all the memory.
const LARGEST_DOCUMENT_BYTES: u64 = 16 << 20;

fn pack(document: &[u8]) -> Vec<u8> {
    compress(document, &EncoderOptions::default())
}

fn unpack(packed: &[u8]) -> Result<Vec<u8>, DecodeError> {
    decompress(packed, &DecoderLimits::for_output(LARGEST_DOCUMENT_BYTES), None)
}

fn main() -> Result<(), DecodeError> {
    let document = "the same words, again and again. ".repeat(1_000);
    let mut packed = pack(document.as_bytes());
    println!("{} bytes became {}", document.len(), packed.len());
    assert_eq!(unpack(&packed)?, document.as_bytes());

    // One bit changes on the disk.
    if let Some(byte) = packed.last_mut() {
        *byte ^= 1;
    }
    assert!(matches!(unpack(&packed), Err(DecodeError::ChecksumMismatch { .. })));
    Ok(())
}
```

What you compress ends with a checksum of four bytes, so damage gives an error and not a wrong document, but for one chance in four billion. The `zstd` program writes it too. The C library does so only when asked: what was made without it may open damaged, with no error.

If what holds your data has a checksum of its own, leave this one out with `with_checksum(ChecksumOption::Omitted)`.

`encode_all` and `decode_all`, in the module `stream`, are shorter, but `decode_all` has no limit. Keep it for data that you made yourself.

## Many documents

A `Compressor` and a `Decoder` keep their memory from one call to the next. Nothing of a document is left in the following one:

```rust
use bitcoin2050_zstd::{Compressor, DecodeError, Decoder, DecoderLimits, EncoderOptions};

fn main() -> Result<(), DecodeError> {
    let mut compressor = Compressor::new(EncoderOptions::default());
    let mut decoder = Decoder::new(DecoderLimits::for_output(1 << 20));

    let mut packed = Vec::new();
    let mut opened = Vec::new();
    for number in 0..1_000 {
        let document = format!("document {number}, page {number}, line {number}");
        // Both calls empty the vector that they fill.
        compressor.compress_into(document.as_bytes(), &mut packed);
        decoder.decompress_into(&packed, None, &mut opened)?;
        assert_eq!(opened, document.as_bytes());
    }
    Ok(())
}
```

If the document is refused, `opened` is left empty.

## Into memory of your own

`compress_to_buffer` and `decompress_to_buffer` write at the start of a buffer that you give, and say how many bytes they wrote. A buffer of `frame_info::compress_bound(size)` bytes always holds the compressed form of `size` bytes. After opening, the bytes past the length returned are leftovers: do not read them.
