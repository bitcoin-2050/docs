<!-- title: Bulk load a Bitcoin UTXO snapshot into a store, in Rust -->
<!-- description: Fill a bitcoin2050-utxo-store with millions of Bitcoin coins at once in Rust: in key order, with a table of the scripts that many coins share. -->
# Load a whole set

This fills a new store with millions of coins at once, those of a snapshot for instance.

**Not checked here:** that the coins are the true ones. The store takes what you give it: compare their hash first, see [Check a snapshot](../snapshot/check-a-snapshot.md).

To start from a snapshot, do not apply one block with 160 million coins: give the coins in the order of their keys, and the files are written in one pass.

```rust
use std::path::Path;

use bitcoin2050_utxo_store::{
    BlockTag, BulkLoad, Coin, OutPoint, PageStore, PageStoreOptions, ScriptCensus,
};

fn load(
    directory: &Path,
    mut coins: Vec<(OutPoint, Coin)>,
    base: BlockTag,
) -> Result<PageStore, Box<dyn std::error::Error>> {
    // Two looks at the scripts: those that many coins share are kept once.
    let mut census = ScriptCensus::with_capacity(coins.len());
    for (_, coin) in &coins {
        census.add(&coin.script_pubkey);
    }
    let mut ranking = census.into_ranking();
    for (_, coin) in &coins {
        ranking.offer(&coin.script_pubkey);
    }

    let options = PageStoreOptions::default();
    let mut load = BulkLoad::create(directory, ranking.into_table()?, base, options)?;
    coins.sort_by_key(|(outpoint, _)| *outpoint);
    for (outpoint, coin) in coins {
        // The same coin given twice is an error here.
        load.push(outpoint, coin)?;
    }
    let (store, _) = load.finish()?;
    Ok(store)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A thousand coins to the same script.
    let coins = (0..1_000)
        .map(|index| {
            let outpoint = OutPoint { txid: [index as u8; 32], output_index: index };
            let script_pubkey = [&[0x00, 0x14][..], &[7; 20]].concat().into();
            (outpoint, Coin { height: 5, is_coinbase: false, amount_sats: 546, script_pubkey })
        })
        .collect();
    let directory = std::env::temp_dir().join(format!("load-a-set-{}", std::process::id()));
    let store = load(&directory, coins, BlockTag { height: 2_000, block_hash: [9; 32] })?;
    assert_eq!(store.coin_count(), 1_000);
    assert_eq!(store.script_table().len(), 1);
    drop(store);
    std::fs::remove_dir_all(&directory)?;
    Ok(())
}
```

`base` is the block after which these are the coins. The directory must be empty, or not exist.

## The shared scripts

Addresses are used again: on mainnet, two coins out of three pay a script that another coin pays too. The table keeps each of them once, and the coins refer to it. It is worth the two passes, but you can skip them: an empty `ScriptTable::new()` works, and the files are larger.

The table is made at the load, and grows old as people use new addresses. `rebuild_script_table` makes a new one from the coins as they are; the files move to it little by little. `start_script_table_rebuild` does it on another thread while you apply blocks, from the coins already on the disk, and `take_table_report` tells you when it is done. Nothing waits for it: under `SortedRuns`, the runs are written and merged meanwhile.

## With more coins than memory

- Read the coins from your source twice, once for each pass, and once more to push them.
- `ScriptCensus::spilling_into` keeps a part of the count on disk. Then call `into_ranking_from_runs`.
- The coins must come sorted by txid, then by index. Those of a snapshot nearly are.

[`snapshot`](../snapshot/load-into-a-store.md) has a complete program, which reads the file of a node, checks it, loads it and checks the store again.
