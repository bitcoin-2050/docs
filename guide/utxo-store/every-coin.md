<!-- title: Iterate over every unspent Bitcoin coin in Rust -->
<!-- description: Walk the whole Bitcoin UTXO set in Rust in key order, as it stood when you asked, on any thread, while new blocks go on being applied to the store. -->
# Go through every coin

The walk sees the coins as they were when you asked, on any thread, while blocks go on being applied:

```rust
use std::thread;

use bitcoin2050_utxo_store::{
    BlockTag, BulkLoad, Coin, CoinWalkSnapshot, EngineError, OutPoint, PageStoreOptions,
    ScriptTable,
};

/// The coins of one script, and all they are worth.
fn coins_paying(walk: &CoinWalkSnapshot, script: &[u8]) -> Result<(u64, u64), EngineError> {
    let (mut coin_count, mut total_sats) = (0, 0);
    walk.for_each_coin_in_key_order(|_outpoint, coin| {
        if coin.script_pubkey == script {
            coin_count += 1;
            total_sats += coin.amount_sats;
        }
        Ok(())
    })?;
    Ok((coin_count, total_sats))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::temp_dir().join(format!("every-coin-{}", std::process::id()));
    let base = BlockTag { height: 10, block_hash: [0; 32] };
    let options = PageStoreOptions::default();
    let mut load = BulkLoad::create(&directory, ScriptTable::new(), base, options)?;
    for output_index in 0..3 {
        let script_pubkey = if output_index == 0 { [0x52].into() } else { [0x51].into() };
        let coin = Coin { height: 10, is_coinbase: false, amount_sats: 100, script_pubkey };
        load.push(OutPoint { txid: [1; 32], output_index }, coin)?;
    }
    let (store, _) = load.finish()?;

    let walk = store.coin_walk_snapshot()?;
    println!("the coins after block {}", walk.commit().tag.height);
    // The store may go on here, on this thread.
    let walker = thread::spawn(move || coins_paying(&walk, &[0x51]));
    let found = walker.join().map_err(|_| "the walk panicked")??;
    assert_eq!(found, (2, 200));

    drop(store);
    std::fs::remove_dir_all(&directory)?;
    Ok(())
}
```

The coins come in the order of their keys: the txid, then the index. Two stores that hold the same coins give the same walk, whatever their files look like.

## Good to know

- To stop early, return `EngineError::WalkStopped` with your reason.
- A walk keeps the files it reads until it ends. Merges go on meanwhile, so the disk holds a little more. Do not keep a snapshot for hours.
- Walking the whole of mainnet reads every page. To find a few coins you know, ask for them with `coin`.
