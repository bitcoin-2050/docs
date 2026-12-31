<!-- title: Apply and undo Bitcoin blocks on a UTXO set in Rust -->
<!-- description: Create a store of Bitcoin coins on disk in Rust, apply a block whole or not at all, look a coin up, and undo the block when the chain reorganizes. -->
# Apply and undo blocks

This makes a store, applies a block to it, looks a coin up, and undoes the block.

**Not checked here:** that the block is valid, and that it is the next one. The store refuses a coin that does not exist, one that is already there, and an impossible amount. It looks at no script, no sum, no maturity of a coinbase, no work and no height.

You say what the block spends and creates, transaction by transaction. It is applied whole, or not at all:

```rust
use std::path::Path;

use bitcoin2050_utxo_store::{
    BlockChanges, BlockTag, BulkLoad, Coin, CoinCreation, CreationRule, OutPoint,
    PageStoreOptions, ScriptTable, TransactionChanges, UtxoStore,
};

fn follow(directory: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // A new store, empty, before the first block.
    let start = BlockTag { height: 0, block_hash: [0; 32] };
    let options = PageStoreOptions::default();
    let (mut store, _) = BulkLoad::create(directory, ScriptTable::new(), start, options)?.finish()?;

    let outpoint = OutPoint { txid: [7; 32], output_index: 0 };
    let coin = Coin {
        height: 1,
        is_coinbase: true,
        amount_sats: 5_000_000_000,
        script_pubkey: vec![0x51].into(),
    };
    let created = CoinCreation { outpoint, coin, rule: CreationRule::MustBeNew };
    let block = BlockChanges {
        transactions: vec![TransactionChanges { spent: vec![], created: vec![created] }],
    };

    let first = BlockTag { height: 1, block_hash: [1; 32] };
    let undo = store.apply_block_at(&block, first)?;
    assert_eq!(store.coin(&outpoint)?.map(|coin| coin.amount_sats), Some(5_000_000_000));

    // The chain took another way: undo this block, and stand after the one before.
    store.undo_block_at(&block, &undo, first, start)?;
    assert!(store.coin(&outpoint)?.is_none());

    // On the disk for good.
    store.flush()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::temp_dir().join(format!("apply-and-undo-{}", std::process::id()));
    follow(&directory)?;
    std::fs::remove_dir_all(&directory)?;
    Ok(())
}
```

A block that spends a coin twice, or one that never existed, is refused with the name of the coin, and changes nothing. So is an undo of another block than the last one: the store knows it by its height and its hash. What the spent coins held comes back as you give it, since the set no longer has it.

## From a real block

[`validation`](../validation/README.md) turns the bytes of a block into these changes while it checks it:

```rust
use bitcoin2050_consensus::Network;
use bitcoin2050_utxo_store::{ReferenceStore, UtxoStore};
use bitcoin2050_validation::check::{BlockPlace, check_block_at};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Block 170 spends a coin of block 9, which is not in this empty set.
    let bytes = std::fs::read("block.raw")?;
    let checked = check_block_at(BlockPlace::new(Network::Mainnet, 170), &bytes, None)?;

    let mut coins = ReferenceStore::new();
    if let Err(error) = coins.apply_block(checked.changes()) {
        println!("{error}");
    }
    assert_eq!(coins.coin_count(), 0);
    Ok(())
}
```

If you do it yourself: within a transaction the spends come before the creations, and an output that can never be spent (`is_unspendable`) needs no care, the store leaves it out.

## The tag

`apply_block_at` takes the height and the hash of the block. They are saved with the coins, in the same step: when you open the store again, it tells you where it stands. The hash is yours to choose; zeros are fine if you have none.

The store does not compare the tag with the last one. Skip a block, and nothing says so until one of its coins is missing. Compare the height, and the block before, with `last_commit()` yourself.

## Two old exceptions

A creation must be new: `CreationRule::MustBeNew`. Two blocks of mainnet, 91,842 and 91,880, hold a coinbase with the name of an earlier one, and replaced its coins. For these two only, use `MayReplaceExisting`.

## What undoing needs

`SpentCoins` holds the coins that the block spent. Keep it as long as the block can be undone. Nodes that delete their old blocks keep the last 288 at least: do the same. If the chain ever goes back further than you can, the set must be built again. [`swiftsync`](../swiftsync/README.md) has a compact form for it, the one nodes write in their files.

## In memory, for your tests

`ReferenceStore` is the same set in a hash map. Both implement `UtxoStore`: write your program against the trait, and test it without a disk.
