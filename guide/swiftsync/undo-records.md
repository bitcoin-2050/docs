<!-- title: Decode Bitcoin rev.dat undo records in Rust -->
<!-- description: Read and write the undo data a Bitcoin node keeps for each block in its rev*.dat files, in Rust: the coins that the inputs of the block spent. -->
# Read the undo records of a node

For each block, a node writes the coins it spent, to be able to take the block back. `decode_block_undo` reads one of these records. The file of this example is in [`examples-check`](https://github.com/bitcoin-2050/docs/tree/main/examples-check):

```rust
use bitcoin2050_primitives::ByteReader;
use bitcoin2050_swiftsync::{decode_block_undo, encode_block_undo};

/// The coins spent by the blocks of a list of records, each behind its size on four bytes: how many,
/// and what they are worth together.
fn spent_in(bytes: &[u8]) -> Result<(usize, u64), Box<dyn std::error::Error>> {
    let mut reader = ByteReader::new(bytes);
    let (mut spent_count, mut spent_sats) = (0, 0_u64);
    while reader.unread_byte_count() > 0 {
        let size_bytes = usize::try_from(reader.read_u32_le()?)?;
        let record = reader.read_bytes(size_bytes)?;
        let undo = decode_block_undo(record)?;
        for coin in undo.transactions.iter().flatten() {
            spent_count += 1;
            spent_sats = spent_sats.saturating_add(coin.amount_sats);
        }
        // Written again, the same bytes.
        assert_eq!(encode_block_undo(&undo)?, record);
    }
    Ok((spent_count, spent_sats))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (spent_count, spent_sats) = spent_in(&std::fs::read("chain-undo.dat")?)?;
    println!("{spent_count} coins spent, worth {spent_sats} satoshis");
    Ok(())
}
```

`transactions` has one list for each transaction but the coinbase, which spends nothing, and each list one coin for each input. A coin does not say which output it was: the input of the block says it.

## In the files

A `rev*.dat` file frames each record as a `blk*.dat` file frames a block: four bytes for the network, four for the size, then the record, and here a checksum of 32 bytes after it. It has the mask of `xor.dat` too. This crate reads the record alone. To read the files of a node, and find the record of each block, take [`block-files`](../block-files/spent-coins.md).

## For your own store

The same form is a compact way to keep what undoing a block needs. See [Apply and undo blocks](../utxo-store/apply-and-undo.md).
