<!-- title: Create a SwiftSync hints file (BIP456) in Rust -->
<!-- description: Build a SwiftSync hints file from a validated Bitcoin chain in Rust: which outputs of each block are still unspent at a height, in a few bits each. -->
# Make a hints file

A hints file says, for each block, which of its outputs are still unspent at a given height. You can make one if you have the blocks and the final set of coins. This program finds the final set of a chain, block after block, then writes its hints. It checks that each coin spent exists, and neither the scripts nor the amounts: validate the blocks before, with [`validation`](../validation/README.md). Its two files are in [`examples-check`](https://github.com/bitcoin-2050/docs/tree/main/examples-check):

```rust
use bitcoin2050_consensus::Network;
use bitcoin2050_primitives::ByteReader;
use bitcoin2050_swiftsync::{CoinbaseOutputs, HintsfileGenerator, StoreAtTarget};
use bitcoin2050_utxo_store::{BlockChanges, ReferenceStore, UtxoStore};
use bitcoin2050_validation::check::{BlockPlace, check_block_at};

/// What each block of the file spends and creates.
fn changes_in(path: &str) -> Result<Vec<BlockChanges>, Box<dyn std::error::Error>> {
    let bytes = std::fs::read(path)?;
    let mut reader = ByteReader::new(&bytes);
    let mut blocks = Vec::new();
    while reader.unread_byte_count() > 0 {
        let size_bytes = usize::try_from(reader.read_u32_le()?)?;
        let height = u32::try_from(blocks.len())? + 1;
        let place = BlockPlace::new(Network::Regtest, height);
        let checked = check_block_at(place, reader.read_bytes(size_bytes)?, None)?;
        blocks.push(checked.changes().clone());
    }
    Ok(blocks)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let blocks = changes_in("chain-blocks.dat")?;
    let mut coins = ReferenceStore::new();
    for block in &blocks {
        coins.apply_block(block)?;
    }

    let target = StoreAtTarget(&coins);
    let mut generator = HintsfileGenerator::new(u32::try_from(blocks.len())?, &target);
    for (height, block) in (1..).zip(&blocks) {
        generator.add_block(height, block, CoinbaseOutputs::Spendable)?;
    }
    let hints = generator.finish()?;
    println!("{} bytes for {} outputs", hints.bytes.len(), hints.hinted_output_count);
    assert_eq!(hints.unspent_output_count, coins.coin_count() as u64);
    assert_eq!(hints.bytes, std::fs::read("chain-hints.dat")?);
    Ok(())
}
```

The set may be any store of [`utxo-store`](../utxo-store/README.md), or a `HashSet` of outpoints. It must be the set right after the last block, not a later one.

Nobody has to trust you for it. A wrong hint only makes the final check of others fail.

## Two blocks of mainnet

The coinbases of blocks 91,722 and 91,812 were replaced by later ones with the same name, and can never be spent. `CoinbaseOutputs::of_block` knows them. Use it on mainnet, on both sides, instead of `Spendable`.

## By hand

`HintsfileWriter` takes the list of each block:

```rust
use bitcoin2050_swiftsync::{Hintsfile, HintsfileWriter, UnspentIndices};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut writer = HintsfileWriter::new(2);
    // Block 1: nothing is left. Block 2: outputs 3, 7 and 12 are still unspent.
    writer.add_block(&UnspentIndices::default())?;
    writer.add_block(&UnspentIndices::new(vec![3, 7, 12])?)?;
    let file = writer.finish()?;
    assert_eq!(file.len(), 14);

    let hints = Hintsfile::parse_for_height(&file, 2)?;
    assert!(hints.block_unspent_indices(2)?.contains(7));
    assert_eq!(hints.unspent_output_count()?, 3);
    Ok(())
}
```

The numbers are positions among the outputs of the block that can be spent: an `OP_RETURN` is not counted.
