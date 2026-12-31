<!-- title: Prefetch Bitcoin coins to connect blocks faster, in Rust -->
<!-- description: Most of the time of a Bitcoin block goes into waiting for its coins: read those of the next blocks ahead with bitcoin2050-utxo-store, on other threads. -->
# Read the next blocks ahead

With a set larger than your memory, most of the time of a block goes into waiting for the disk. If you know the blocks to come, ask for their coins while you work on the one before:

```rust
use bitcoin2050_utxo_store::{ApplyError, Coin, OutPoint, PageStore};

/// The coins of the next block, asked before the work on the current one, taken after.
fn coins_of_next_block(
    store: &mut PageStore,
    next_inputs: Vec<OutPoint>,
    work_on_the_current_block: impl FnOnce(&mut PageStore) -> Result<(), ApplyError>,
) -> Result<Vec<Option<Coin>>, ApplyError> {
    let ahead = store.read_ahead(next_inputs.clone());
    // The disk is read meanwhile, on other threads.
    work_on_the_current_block(store)?;
    store.coins_read_together_after(&next_inputs, ahead)
}
```

The answer is the same as without it. What was read ahead serves only while it is still true: if the current block spends one of these coins, you are told so. And a coin that could not be read is an error, never "absent".

## Four ways, from the simplest

| Method | When |
| --- | --- |
| `coins_read_together` | you have a list of coins to find now: they are read at the same time, not one after the other |
| `coins` | the same list, when its pages are in memory already: your own thread finds them all, faster than one by one |
| `prefetch_next_block` | you apply blocks to the store itself, and know the next one: give it the same `Arc<BlockChanges>` |
| `read_ahead`, then `coins_read_together_after` | you keep a cache in front, and look the coins up yourself |

`PageStoreOptions::read_ahead_threads` says how many threads read: 32 by default. They spend their time waiting for the disk, so there can be more of them than your machine has processors.
