<!-- title: Validate Bitcoin blocks with the UTXO set on disk, in Rust -->
<!-- description: Validate Bitcoin blocks in Rust with the set of coins on disk, using bitcoin2050-utxo-store through OrderedStore, or a set of your own. -->
# Keep the coins on disk

This validates blocks with the coins in a store on the disk, and not in memory.

**Not checked here:** the place of the blocks in the chain, as for [a few blocks](a-few-blocks.md).

`PreparedSet` holds the coins in memory. For the whole of mainnet they are about 160 million, and a disk is a better place. Any store of [`utxo-store`](../utxo-store/README.md) serves, through `OrderedStore`:

```rust
use std::num::NonZeroUsize;

use bitcoin2050_consensus::Network;
use bitcoin2050_utxo_store::{
    BlockTag, BulkLoad, PageStore, PageStoreOptions, ScriptTable,
};
use bitcoin2050_validation::{
    ChainSegment, ExecutionError, ExecutionReport, OrderedStore, PipelineOptions, ScriptVerifier,
    UndoRetention, validate_in_pipeline,
};

fn connect(
    store: &mut OrderedStore<PageStore>,
    segment: &ChainSegment<'_>,
) -> Result<ExecutionReport, ExecutionError> {
    let threads = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
    let options = PipelineOptions::with_threads(threads);
    validate_in_pipeline(store, segment, &ScriptVerifier::new(), options, UndoRetention::Keep)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::temp_dir().join(format!("coins-on-disk-{}", std::process::id()));
    // An empty store, before the first block.
    let start = BlockTag { height: 0, block_hash: [0; 32] };
    let options = PageStoreOptions::default();
    let (store, _) = BulkLoad::create(&directory, ScriptTable::new(), start, options)?.finish()?;
    let mut store = OrderedStore(store);

    let no_block: [Vec<u8>; 0] = [];
    let report = connect(&mut store, &ChainSegment::new(Network::Mainnet, 1, &no_block))?;
    assert_eq!(report.outcome.confirmed_block_count, 0);
    assert_eq!(store.0.coin_count(), 0);

    drop(store);
    std::fs::remove_dir_all(&directory)?;
    Ok(())
}
```

The store inside is `store.0`: flush it when you want its blocks to be safe on the disk.

## Go faster

`OrderedStore` is the simplest way, not the fastest: it reads a coin when the block that spends it has its turn, and the thread that connects blocks waits for the disk. A cache before the store changes that. Write a set of your own by implementing `OrderedSet`. Two functions are needed:

- `connect_checked` applies a block, whole or not at all, and returns the coins it spent;
- `disconnect_connected` undoes the last one.

Three more have a default, and are where time is won. `key_preparer` hashes the keys on other threads. `read_ahead` tells you of a checked block that waits for its turn, and `read_ahead_unchecked` of the blocks of the batch after: start reading their coins there.

## The rule to keep

A set must refuse a block that spends a coin it does not have, or that makes one it already has, with `ApplyError::MissingCoin` or `ApplyError::DuplicateCoin`, and be unchanged after. These two are verdicts: the block is invalid. A disk that fails must give `ApplyError::Storage`, which is not one.
