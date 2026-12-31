<!-- title: Store a Bitcoin block in fewer bytes with Rust -->
<!-- description: Pack, compress and checksum a Bitcoin block in one call in Rust, read it back byte for byte, and choose between the smallest size and the fastest reading. -->
# Store a block

`store_block` makes a record ready to write on disk, and `read_stored_block` gives the block back. You need the bytes of a block, here in a file `block.raw`. A node gives them in hexadecimal, with `getblock <hash> 0`: write its answer in `block.hex`, then `xxd -r -p block.hex > block.raw`.

```rust
use bitcoin2050_block_codec::{
    BlockCompression, BlockLayout, CompressionLevel, StoredLayout, read_stored_block, store_block,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The raw bytes of a block, from a file, a node or an explorer.
    let block = std::fs::read("block.raw")?;

    let compression = BlockCompression::Zstd(CompressionLevel::DEFAULT);
    let stored = store_block(&block, BlockLayout::PackedWhenSmaller, compression)?;
    println!("{} bytes became {}", block.len(), stored.record.len());
    match stored.layout {
        StoredLayout::Packed => println!("packed, then compressed"),
        StoredLayout::Serialized(reason) => println!("kept as it is: {reason:?}"),
    }

    // Later, from `stored.record` alone.
    assert_eq!(read_stored_block(&stored.record)?, block);
    Ok(())
}
```

The record says itself how it was made: `read_stored_block` needs nothing else. It ends with a checksum of all that it holds.

## A block that cannot be packed

It is stored as it is, and `stored.layout` says why. So every block has a record, and half a block too, without an error: look at `stored.layout` if you must know that a block came whole. Only bytes larger than any block, 4,000,000, are refused.

## The choices

- **The level** goes up to 22, as for any zstd. The default is 3: above it, a block takes longer to write, for a record that is hardly smaller. `BlockCompression::None` packs without compressing.
- **The layout**: `Serialized` keeps the raw block and only compresses it. The record of an ordinary block is larger, and most are read back slower. A block where most transactions spend the one just before is read back faster that way: when it is packed, their txids are computed again. `Smallest` makes the two and keeps the smaller: it takes about twice the time to write, and gains on unusual blocks alone, thousands of transactions that are the same but for a few bytes for example.

Try both on your own blocks before you store a million of them: old blocks and recent ones do not behave alike.

## In a file

The record does not hold its own length. If you put many in one file, write the length before each, or keep an index of the places.
