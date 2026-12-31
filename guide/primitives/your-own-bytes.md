<!-- title: Read CompactSize and other Bitcoin formats in Rust -->
<!-- description: Use ByteReader and ByteSink to read and write other Bitcoin formats in Rust: integers, CompactSize and byte strings, with positions in errors. -->
# Read bytes of your own

Other formats are made of the same pieces as a block: numbers in little-endian, `CompactSize`, strings of bytes behind their length. `ByteReader` reads them, and every error has the position of the fault. This is the start of a `merkleblock` message, up to its list of hashes:

```rust
use bitcoin2050_primitives::{
    BlockHeader, ByteReader, DecodeError, Hash256, Txid, write_compact_size,
};

struct FilteredBlock {
    header: BlockHeader,
    transaction_count: u32,
    hashes: Vec<Txid>,
}

fn decode(bytes: &[u8]) -> Result<FilteredBlock, DecodeError> {
    let mut reader = ByteReader::new(bytes);
    let header = BlockHeader::decode(&mut reader)?;
    let transaction_count = reader.read_u32_le()?;
    let hash_count = reader.read_size_or_count()?;
    // Nothing is reserved for a count that a stranger announces.
    let mut hashes = Vec::new();
    for _ in 0..hash_count {
        hashes.push(Txid::from_hash(Hash256::from_bytes(reader.read_array()?)));
    }
    reader.expect_end()?;
    Ok(FilteredBlock { header, transaction_count, hashes })
}

fn encode(block: &FilteredBlock) -> Vec<u8> {
    let mut bytes = block.header.encode();
    bytes.extend(block.transaction_count.to_le_bytes());
    write_compact_size(&mut bytes, block.hashes.len() as u64);
    for txid in &block.hashes {
        bytes.extend(txid.as_hash().as_bytes());
    }
    bytes
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let block = std::fs::read("block.raw")?;
    let mut bytes = block.get(..80).ok_or("no header")?.to_vec();
    bytes.extend([2, 0, 0, 0, 1]);
    bytes.extend([7; 32]);
    assert_eq!(encode(&decode(&bytes)?), bytes);

    // One byte too few: the error says where, and what was missing.
    bytes.pop();
    if let Err(error) = decode(&bytes) {
        assert_eq!(error.position_bytes, 85);
        println!("{error}");
    }
    Ok(())
}
```

## The methods

- `read_u8`, `read_u16_le`, `read_u32_le`, `read_u64_le`, `read_i32_le`, `read_i64_le`: numbers.
- `read_compact_size`: a number of one to nine bytes. A longer form than needed is refused.
- `read_size_or_count`: the same for a size or a count, refused above 32 MiB, as nodes do.
- `read_length_prefixed_bytes`: a size, then that many bytes, borrowed from the input.
- `read_bytes`, `read_array`: bytes, borrowed or copied.
- `consumed_bytes`, `unread_byte_count`, `expect_end`: where you are.

## Write

An encoder writes into a `ByteSink`. A `Vec<u8>` is one. So is a `Sha256`, to hash without a buffer, and a `ByteCounter`, to know a size without writing anything. `encode_into` takes any of them:

```rust
use bitcoin2050_primitives::{BlockHeader, BlockHash, Hash256, Sha256};

/// What `block_hash` does: no buffer in between.
fn hash_of(header: &BlockHeader) -> BlockHash {
    let mut hasher = Sha256::new();
    header.encode_into(&mut hasher);
    BlockHash::from_hash(Hash256::from_first_sha256_pass(hasher))
}
```
