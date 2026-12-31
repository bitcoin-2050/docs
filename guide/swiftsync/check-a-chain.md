<!-- title: Validate Bitcoin blocks out of order with SwiftSync in Rust -->
<!-- description: A complete SwiftSync program in Rust: read blocks, the coins they spend and a hints file, apply them in any order, and compare the two sums at the end. -->
# Check a chain

This checks the coins of a whole chain, its blocks taken in any order.

**Not checked here:** the scripts, the amounts, the maturity of the coinbases, the difficulty, the times and the lock times, and whether another chain has more work. SwiftSync only proves that each coin spent had been created, and was spent once. The rest is yours, on each block: see [Apply the rules left to you](../validation/what-is-left.md), [`validation`](../validation/README.md) and [`script`](../script/README.md).

You need three things: the blocks, the coins that each one spends, and a hints file for the height of the last one. Only the blocks are proved by their work. The two others may come from anyone.

This program checks a chain of 230 blocks made by a node, starting from the last one. Its three files are in [`examples-check`](https://github.com/bitcoin-2050/docs/tree/main/examples-check):

```rust
use bitcoin2050_consensus::{ChainParameters, Network};
use bitcoin2050_primitives::{BlockHeader, ByteReader, DecodeError};
use bitcoin2050_swiftsync::{
    Aggregates, CoinHasher, CoinbaseOutputs, HintedBlock, Hintsfile, Salt, apply_hints,
    decode_block_undo, first_repeated_coinbase,
};
use bitcoin2050_validation::check::{BlockPlace, check_block_at};

/// A list of byte strings, each behind its size on four bytes.
fn list_in(path: &str) -> Result<Vec<Vec<u8>>, Box<dyn std::error::Error>> {
    let bytes = std::fs::read(path)?;
    let mut reader = ByteReader::new(&bytes);
    let mut items = Vec::new();
    while reader.unread_byte_count() > 0 {
        let size_bytes = usize::try_from(reader.read_u32_le()?)?;
        items.push(reader.read_bytes(size_bytes)?.to_vec());
    }
    Ok(items)
}

/// Whether each block names the one before, from the genesis block of regtest on.
fn follow_each_other(blocks: &[Vec<u8>]) -> Result<bool, DecodeError> {
    let mut previous_hash = ChainParameters::REGTEST.genesis_block_hash();
    for bytes in blocks {
        let header = BlockHeader::decode(&mut ByteReader::new(bytes))?;
        if header.previous_block_hash != previous_hash {
            return Ok(false);
        }
        previous_hash = header.block_hash();
    }
    Ok(true)
}

/// Checks a regtest chain from height 1, and returns how many coins it leaves.
fn check(
    blocks: &[Vec<u8>],
    undo_records: &[Vec<u8>],
    hints: &[u8],
) -> Result<usize, Box<dyn std::error::Error>> {
    // A block without its coins must stop here, not be left out.
    if blocks.len() != undo_records.len() {
        return Err("not one record of spent coins for each block".into());
    }
    if !follow_each_other(blocks)? {
        return Err("these blocks are not a chain".into());
    }
    let hints = Hintsfile::parse_for_height(hints, u32::try_from(blocks.len())?)?;

    // A new secret each time: without it, someone could prepare lies that cancel out.
    let hasher = CoinHasher::new(&Salt::from_operating_system()?);
    let mut sums = Aggregates::ZERO;
    let mut coinbases = Vec::new();
    let mut unspent = Vec::new();

    // In any order, on any thread: here from the last block to the first.
    for (index, (bytes, record)) in blocks.iter().zip(undo_records).enumerate().rev() {
        let height = u32::try_from(index)? + 1;
        // The rules of the block alone, and what it spends and creates.
        let checked = check_block_at(BlockPlace::new(Network::Regtest, height), bytes, None)?;
        let block_hash = checked.block().block_hash();
        let outcome = apply_hints(
            &HintedBlock {
                height,
                changes: checked.changes(),
                spent_coins: &decode_block_undo(record)?,
                hints: &hints.block_unspent_indices(height)?,
                coinbase_outputs: CoinbaseOutputs::of_block(Network::Regtest, height, &block_hash),
            },
            &hasher,
        )?;
        // Here, check the scripts, the amounts and the maturity with `outcome.spent`, and the place
        // of the block: its difficulty, its times, its height and its lock times.
        sums = sums.combined_with(outcome.aggregates);
        coinbases.extend(outcome.coinbase);
        unspent.extend(outcome.survivors);
    }

    if first_repeated_coinbase(&mut coinbases).is_some() || !sums.are_equal() {
        return Err("a hint, a coin or the chain is wrong".into());
    }
    Ok(unspent.len())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let blocks = list_in("chain-blocks.dat")?;
    let undo_records = list_in("chain-undo.dat")?;
    let hints = std::fs::read("chain-hints.dat")?;
    let coin_count = check(&blocks, &undo_records, &hints)?;
    println!("{coin_count} coins after block {}", blocks.len());
    Ok(())
}
```

## On many threads

Give the blocks to as many threads as you like, a clone of the hasher to each, and add their sums at the end with `combined_with`. Every thread must use the same salt.

## Two last checks

- **The sums are equal**: every coin given was the right one, and was spent once.
- **No two coinbases have the same txid**: `first_repeated_coinbase` looks at all of them. The sums alone cannot see that case.

Until both are done, nothing is proved. Do not use the final set before.

## If the answer is no

Check the chain in the usual way, block after block: it will tell you whether the chain is wrong, or whether you were lied to.
