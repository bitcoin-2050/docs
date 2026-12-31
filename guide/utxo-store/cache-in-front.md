<!-- title: Write-back cache for the Bitcoin UTXO set in Rust -->
<!-- description: Keep recent Bitcoin coins in a cache in front of bitcoin2050-utxo-store in Rust, and write its net change to disk in one atomic step with write_run_at. -->
# Put a cache in front

A node that catches up on years of blocks creates many coins that are spent a few blocks later. Writing them to disk is work for nothing. Keep them in a cache of your own, and write only what is left, from time to time.

The store takes the change of a cache in one step: the coins to add, and those to remove. This needs the policy `SortedRuns`.

```rust
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bitcoin2050_utxo_store::{
    BlockTag, BulkLoad, Coin, OutPoint, PageStoreOptions, RunCounts, RunSource, ScriptTable,
    UtxoStore, YoungZonePolicy,
};

/// What a cache changed since it was last written.
#[derive(Default)]
struct CacheChange {
    added: HashMap<OutPoint, Coin>,
    /// Coins of the store that were spent. One made and spent in the cache is in neither list.
    removed: HashSet<OutPoint>,
}

impl RunSource for CacheChange {
    fn for_each_coin<'source>(
        &'source self,
        visit: &mut dyn FnMut(&'source OutPoint, &'source Coin),
    ) {
        for (outpoint, coin) in &self.added {
            visit(outpoint, coin);
        }
    }

    fn for_each_deletion<'source>(&'source self, visit: &mut dyn FnMut(&'source OutPoint)) {
        self.removed.iter().for_each(|outpoint| visit(outpoint));
    }

    fn counts(&self) -> RunCounts {
        RunCounts { coins: self.added.len() as u64, deletions: self.removed.len() as u64 }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::temp_dir().join(format!("cache-in-front-{}", std::process::id()));
    let start = BlockTag { height: 0, block_hash: [0; 32] };
    let options = PageStoreOptions {
        young_zone_policy: YoungZonePolicy::SortedRuns,
        ..PageStoreOptions::default()
    };
    let (mut store, _) = BulkLoad::create(&directory, ScriptTable::new(), start, options)?.finish()?;

    let coin = |amount_sats| Coin {
        height: 1,
        is_coinbase: false,
        amount_sats,
        script_pubkey: vec![0x51].into(),
    };
    let [first, second] = [0, 1].map(|output_index| OutPoint { txid: [7; 32], output_index });

    // Blocks 1 to 500 made one coin that is still there.
    let mut change = CacheChange::default();
    change.added.insert(first, coin(1_000));
    store.write_run_at(Arc::new(change), BlockTag { height: 500, block_hash: [5; 32] })?;

    // Blocks 501 to 900 spent it, and made another one.
    let mut change = CacheChange::default();
    change.removed.insert(first);
    change.added.insert(second, coin(900));
    store.write_run_at(Arc::new(change), BlockTag { height: 900, block_hash: [9; 32] })?;

    assert_eq!(store.last_commit().tag.height, 900);
    assert!(store.coin(&first)?.is_none());
    assert_eq!(store.coin(&second)?, Some(coin(900)));

    // Blocks 901 to 950 spent that one too. The disk works while you connect the next blocks.
    let mut change = CacheChange::default();
    change.removed.insert(second);
    let change = Arc::new(change);
    let tag = BlockTag { height: 950, block_hash: [3; 32] };
    let on_disk = store.start_run_write(change.clone(), tag)?;
    // Until the write is finished, what it changes is looked up in `change` first.
    assert!(change.removed.contains(&second));
    assert!(on_disk.wait());
    store.finish_run_write()?;
    assert!(store.coin(&second)?.is_none());
    drop(store);
    std::fs::remove_dir_all(&directory)?;
    Ok(())
}
```

When `write_run_at` returns, the change and its tag are on the disk. A crash before that leaves the store at its last write: your program then applies the blocks after it again.

## Write while the next blocks come

`write_run_at` keeps you waiting while the disk works. The last write of the example does not: `start_run_write` starts it, you connect the next blocks, and `finish_run_write` ends it later.

- Until it is finished, the store may answer as before the write or as after it. So `change` comes first: a coin it adds is there, a coin it removes is gone.
- `finish_run_write` waits for the end of the write. A second write, a block applied to the store, a flush: each finishes the first one by itself.
- `on_disk.wait()` tells another thread that the write is on the disk: delete old block files after that, not before.
- If your blocks must be on the disk before the coins, say so in `RunSource::wait_until_ready`. The thread that writes waits there. An error stops the store, and nothing is written.

## What you answer for

- Each coin you remove is one that the store holds, and that you read from it since the last write. The store does not check: that would cost the reads you are trying to avoid.
- The lists may be in any order. They are gone through several times, and must give the same thing each time.
- Look a coin up in your cache first, then in the store.

## When the chain goes back

Write the cache first, then undo the blocks on the store with `undo_block_at`, one by one from the last. A block that came with `write_run_at` is undone like any other, with what it spent: keep that for each block, not only the change of the cache. Then start with an empty cache.

## When runs pile up

Each write adds a run, a small sorted file. A thread merges them into the main files. If you write faster than it merges, `write_run_at` waits. Write less often, with a larger cache.

While you catch up on many blocks, ask for `RoundStart::AtAQuarter` in the options: the main files are written again 2.5× less often, and the runs take more room meanwhile. Once you have caught up, `store.start_rounds_at(RoundStart::AtATenth)` goes back to the usual pace, without opening the store again.

A directory with runs must be opened with the same policy: otherwise you get `EngineError::RunsWithoutTheirPolicy`.
