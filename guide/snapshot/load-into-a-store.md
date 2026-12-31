<!-- title: Load a Bitcoin UTXO snapshot into a database in Rust -->
<!-- description: Check a Bitcoin UTXO snapshot in Rust, load its coins into a bitcoin2050-utxo-store on disk, then follow the chain from that block. -->
# Load it into a store

Once the coins are in a [`utxo-store`](../utxo-store/README.md), you can find any of them, and follow the chain from there. This program is for a snapshot that fits in memory. The file it reads, a small one, is in [`examples-check`](https://github.com/bitcoin-2050/docs/tree/main/examples-check):

```rust
use std::fs::File;
use std::path::Path;

use bitcoin2050_snapshot::{
    Network, ReadProgress, SetHasher, SnapshotAnchor, SnapshotCoin, SnapshotReader, UtxoSetHash,
};
use bitcoin2050_utxo_store::{
    BlockTag, BulkLoad, PageStore, PageStoreOptions, ScriptCensus, ScriptTable,
};

/// The table of the scripts that many coins share.
fn shared_scripts(coins: &[SnapshotCoin]) -> Result<ScriptTable, Box<dyn std::error::Error>> {
    let mut census = ScriptCensus::with_capacity(coins.len());
    coins.iter().for_each(|coin| census.add(&coin.coin.script_pubkey));
    let mut ranking = census.into_ranking();
    coins.iter().for_each(|coin| ranking.offer(&coin.coin.script_pubkey));
    Ok(ranking.into_table()?)
}

/// Loads the file at `snapshot` into a new store in `directory`, if its coins are those of `anchor`.
fn load(
    snapshot: &Path,
    anchor: &SnapshotAnchor,
    directory: &Path,
) -> Result<PageStore, Box<dyn std::error::Error>> {
    // Read, and hash on the way. No store is made before the hash is right.
    let mut reader = SnapshotReader::open(File::open(snapshot)?)?;
    let mut hasher = SetHasher::new();
    let mut coins = Vec::new();
    let mut coin = SnapshotCoin::empty();
    while reader.read_coin(&mut coin)? == ReadProgress::CoinRead {
        hasher.add(&coin)?;
        coins.push(coin.clone());
    }
    if hasher.finish()? != anchor.hash_serialized() {
        return Err("these are not the coins of that block".into());
    }

    // The store wants the coins by txid, then by number: the file has another order.
    coins.sort_by_key(|coin| coin.outpoint);
    let base = BlockTag {
        height: anchor.base_height(),
        block_hash: *anchor.base_block_hash().as_hash().as_bytes(),
    };
    let options = PageStoreOptions::default();
    let mut load = BulkLoad::create(directory, shared_scripts(&coins)?, base, options)?;
    for coin in coins {
        load.push(coin.outpoint, coin.coin)?;
    }
    let (store, _) = load.finish()?;
    Ok(store)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let anchor = SnapshotAnchor::from_trusted_values(
        Network::Regtest,
        114,
        "552b2a9fbb00b5ddd353bda64b905adaff60ae37ccbf5587cf9a6e19a0607e82".parse()?,
        UtxoSetHash::from_display_hex(
            "8745328347f9286e0ae0267cd38503a34115d2c325d5754bd111a6d3453a84ed",
        )?,
    );
    let directory = std::env::temp_dir().join(format!("from-a-snapshot-{}", std::process::id()));
    let store = load(Path::new("utxo.dat"), &anchor, &directory)?;
    println!("{} coins after block {}", store.coin_count(), store.last_commit().tag.height);

    drop(store);
    std::fs::remove_dir_all(&directory)?;
    Ok(())
}
```

The next block to apply is the one after `base`.

## The whole of mainnet

The coins of mainnet do not fit in the memory of most computers. The repository has a complete program for them, `examples/load_snapshot.rs`. It takes the five snapshots of mainnet [whose hash nodes know](check-a-snapshot.md#the-blocks-that-are-known), and refuses one made with `latest`. It reads the file four times: to check it, twice for the shared scripts, and once to load it while checking it again, for the file may have changed. Then it reads the store back, and compares the hash once more.

```sh
git clone https://github.com/bitcoin-2050/snapshot && cd snapshot
cargo run --release --example load_snapshot -- utxo.dat coins/
```

The coins of a transaction come together in the file, but their numbers may not be in order: it sorts them one transaction at a time.

## On several threads

`SnapshotFile` cuts the file between two transactions, and each thread reads its own part. The file is read three times: once to check it and to count the scripts, once to make their table, once to load.

```rust,no_run
use std::path::Path;
use std::thread;

use bitcoin2050_snapshot::{SnapshotAnchor, SnapshotCoin, SnapshotFile, check_store};
use bitcoin2050_utxo_store::{BlockTag, BulkLoad, PageStore, PageStoreOptions, SharedCensus};

fn load(
    snapshot: &Path,
    anchor: &SnapshotAnchor,
    directory: &Path,
) -> Result<PageStore, Box<dyn std::error::Error>> {
    let threads = thread::available_parallelism()?;

    // Check the file, and count the scripts that many coins share on the way.
    let census = SharedCensus::spilling_into(Path::new("scripts-counted"), 1 << 20);
    let count_scripts = || {
        let mut counted = census.borrow();
        move |coin: &SnapshotCoin| counted.add(&coin.coin.script_pubkey)
    };
    let file = SnapshotFile::verify(snapshot, anchor, threads, &count_scripts)?;
    let mut ranking = census.into_ranking(threads)?;
    ranking.offer_in_parts(&file, threads)?;

    let base = BlockTag {
        height: anchor.base_height(),
        block_hash: *anchor.base_block_hash().as_hash().as_bytes(),
    };
    let options = PageStoreOptions::default();
    let parts = file.in_parts_of(options.segment_target_bytes);
    let mut load = BulkLoad::create(directory, ranking.into_table()?, base, options)?;
    load.push_in_parts(&parts, threads)?;
    let (store, _) = load.finish()?;
    // The file may have changed since its check: the coins are read back from the store.
    check_store(&store, anchor, threads)?;
    Ok(store)
}
```

`finish` reads every page back, but it does not know which coins are the true ones. `check_store` hashes those of the store, and compares with the anchor. If it refuses them, remove the directory.

## Nothing unchecked is left

Do not call `finish` before the file has passed its check. Until then the directory holds no store, and nothing can open it by mistake.
