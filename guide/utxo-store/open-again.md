<!-- title: Recover a Bitcoin UTXO database after a crash, in Rust -->
<!-- description: Open a bitcoin2050-utxo-store again after a stop or a power cut: at which block it stands, which blocks to apply again, and how to lose nothing. -->
# Open it again

Cut the power or kill the process at any moment. The store opens at one of its last blocks, never between two, and tells you which. Apply the blocks after it again. The first time, there is no store yet: `open_or_create` makes an empty one.

```rust
use std::path::Path;

use bitcoin2050_utxo_store::{BlockChanges, BlockTag, PageStore, PageStoreOptions};

/// The store in `directory`, or a new one, as it is before block 1.
fn open(directory: &Path) -> Result<PageStore, Box<dyn std::error::Error>> {
    let start = BlockTag { height: 0, block_hash: [0; 32] };
    let (store, report) =
        PageStore::open_or_create(directory, start, PageStoreOptions::default())?;
    println!("the coins after block {}", store.last_commit().tag.height);
    for file in &report.deleted_files {
        println!("left by an interrupted step, and deleted: {file}");
    }
    Ok(store)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::temp_dir().join(format!("open-again-{}", std::process::id()));
    let mut store = open(&directory)?;
    let empty_block = BlockChanges { transactions: vec![] };
    store.apply_block_at(&empty_block, BlockTag { height: 1, block_hash: [1; 32] })?;
    store.flush()?;
    drop(store);

    let store = open(&directory)?;
    assert_eq!(store.last_commit().tag.height, 1);
    drop(store);
    std::fs::remove_dir_all(&directory)?;
    Ok(())
}
```

A creation that was cut starts again by itself. `open`, without the creation, is for a program that must find a store: it gives `NoManifest` when there is none, and leaves nothing in the directory.

An opening that fails for another reason must never be answered by a new empty store: it would hide the damage. `open_or_create` never does.

## What can be lost

| `Durability` | A crash loses |
| --- | --- |
| `AtCheckpoints`, the default | at most the blocks since the last round of maintenance or the last `flush` |
| `EveryUnit` | nothing: each block is synced to the disk, and slower |

A power cut takes nothing of what came before the last `flush`: call it before you tell somebody that a step is done. With the default, you apply the blocks since then again: keep the last ones, or ask a node. One that deletes its old blocks has the last 288 at least.

A bad copy may miss a file. The store refuses to open and names it: put a whole copy back. One file is different, `SYNCED`, which says up to which block nothing can be lost. Without it the store opens, and cannot see that a journal was cut: `is_synced_mark_lost` says so in the `RecoveryReport` that comes with the store. Compare `last_commit` with the last block that you know.

## Go back further

If your chain changed while the program was stopped, undo the blocks that are no longer in it. You need what each of them spent: keep it on disk too, and write it before the coins are flushed. `SpentCoins::to_bytes` gives its bytes, with a checksum, and `SpentCoins::from_bytes` reads them.

## Opening takes time

Every page is read back and checked, so that damage already there is found at once and not in the middle of a block. The larger the set, the longer it takes.
