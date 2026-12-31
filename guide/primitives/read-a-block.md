<!-- title: Read a raw Bitcoin block in Rust: bitcoin2050-primitives -->
<!-- description: Decode a raw Bitcoin block in Rust: its hash, its header, its transactions, its size and its weight, from a file, a node or an explorer. -->
# Read a block

Put the raw bytes of a block in `block.raw`: they come from a file, from a node or from an explorer.

```rust
use bitcoin2050_primitives::Block;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("block.raw")?;
    let block = Block::decode_exact(&bytes)?;

    println!("block {}", block.block_hash());
    println!("after {}", block.header.previous_block_hash);
    println!("mined at {}, {} transactions", block.header.time, block.transactions.len());
    println!("{} bytes, weight {}", block.total_size_bytes(), block.weight_units());

    for transaction in &block.transactions {
        println!("  {}: {} outputs", transaction.txid(), transaction.outputs.len());
    }
    Ok(())
}
```

If you have the block in hexadecimal, as `getblock <hash> 0` of a node gives it, turn it into bytes first: `bitcoin2050_primitives::hex::decode(text.trim())?`.

## Two ways to end

- `decode_exact` wants the block and nothing after it. Take it when you know the size: a file, a record of your own, an answer of a node.
- `decode` reads from a `ByteReader`, and leaves what follows unread. Nodes read a block message this way, and ignore what comes after the last transaction.

## The header alone

It is the first 80 bytes, and it is enough to know the hash of the block:

```rust
use bitcoin2050_primitives::{BlockHeader, ByteReader, DecodeError};

fn print_header(bytes: &[u8]) -> Result<(), DecodeError> {
    let header = BlockHeader::decode(&mut ByteReader::new(bytes))?;
    println!("{} at {}", header.block_hash(), header.time);
    Ok(())
}
```

The time is that of the miner's clock, in seconds since 1970. `bits` is the target of the proof of work in its short form: [`consensus`](../consensus/README.md) reads it.
