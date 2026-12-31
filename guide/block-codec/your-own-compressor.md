<!-- title: Preprocess Bitcoin blocks before any compressor, in Rust -->
<!-- description: Use only the packing step of bitcoin2050-block-codec in Rust: templates, signature frames and repeated txids removed, then compress with the tool you like. -->
# Use your own compressor

`encode_block` only removes and sorts. What it gives nearly always compresses better than the block itself, a tiny one apart. Here with zstd, and yours goes in the same place:

```rust
use bitcoin2050_block_codec::{MAX_PACKED_SIZE_BYTES, decode_block, encode_block};
use bitcoin2050_zstd::{
    CompressionLevel, DecoderLimits, EncoderOptions, compress, decompress,
};

fn pack(block: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let packed = encode_block(block)?;
    // Your compressor goes here.
    let options = EncoderOptions::new(CompressionLevel::new(19)?);
    Ok(compress(&packed, &options))
}

fn unpack(compressed: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    // Without a limit, a damaged file could ask for all your memory.
    let limits = DecoderLimits::for_output(MAX_PACKED_SIZE_BYTES as u64);
    let packed = decompress(compressed, &limits, None)?;
    Ok(decode_block(&packed)?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let block = std::fs::read("block.raw")?;
    let compressed = pack(&block)?;
    println!("{} bytes became {}", block.len(), compressed.len());
    assert_eq!(unpack(&compressed)?, block);
    Ok(())
}
```

The result is decoded once before you get it: you never receive bytes that would not give your block back.

**There is no checksum in the packed form.** This compressor adds one. If yours does not, add your own: a damaged byte in the middle of a signature still gives a block, and not yours.

## Several blocks together

Blocks that follow each other look alike. If you do not need to read them one by one, put several packed blocks in one compressed frame, or train a dictionary on them: see [`zstd`](../zstd/dictionaries.md).
