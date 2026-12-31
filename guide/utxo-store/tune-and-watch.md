<!-- title: Tune a Bitcoin UTXO store: memory, disk and read threads -->
<!-- description: The options of bitcoin2050-utxo-store and their defaults, and how to read its disk usage, its memory and where its time goes from a Rust program. -->
# Tune it and watch it

The defaults suit the coins of mainnet on a solid-state drive. Change one thing at a time, and measure.

## The options

| Field of `PageStoreOptions` | Default | What it changes |
| --- | ---: | --- |
| `young_age_blocks` | 1,000 | a coin stays in memory until it is this old; more memory, and fewer writes, for recent coins are spent first |
| `checkpoint_interval_units` | 144 | a round of maintenance every this many blocks: after a crash, at most that many to apply again |
| `merge_cycle_checkpoints` | 7 | each file is rewritten once in this many rounds; more, and spent coins stay longer on the disk |
| `durability` | `AtCheckpoints` | or `EveryUnit`: see [Open it again](open-again.md) |
| `read_ahead_threads` | 32 | threads that read pages |
| `page_cache_bytes` | 64 MiB | memory for pages already read and checked: give it more if you look for the same coins again and again, or if the whole set fits in it; 0 to follow the chain alone, which seldom spends two coins of one page |
| `page_target_bytes` | 4,096 | the size of a page: a coin costs one read of this size |
| `segment_target_bytes` | 64 MiB | the size of a file, and the room a merge needs beside it; each file stays open, see below |
| `young_zone_policy` | `AgeInMemory` | or `SortedRuns`: see [Put a cache in front](cache-in-front.md) |
| `compacting_threads` | one up to four processors, two up to eight, then three | under `SortedRuns`, the threads that merge the runs into the files, beside those that write the runs; up to five more help while a write waits for them |
| `file_obfuscation` | `RandomKey` | or `Clear`, for a new store: see [Your files](safety.md) |

## The open files

The store keeps one file open for each 64 MiB that it holds. A system counts them: most Linux allow a program 1,024 open files, which is a set of 60 GB, and a terminal of macOS 256, which is 14 GB. For a larger set, ask for more with `ulimit -n 4096`, or with `LimitNOFILE=4096` in a service of systemd, or make the files larger with `segment_target_bytes`. When none is left, the store stops with `Too many open files`, and nothing is lost: open it again.

## What it tells

```rust
use bitcoin2050_utxo_store::{PageStore, UtxoStore};

fn report(store: &PageStore) {
    let disk = store.disk_usage();
    println!("{} coins, {} bytes on disk", store.coin_count(), disk.total_bytes());
    println!("{} bytes for the shared scripts", disk.table_bytes);

    let layers = store.layer_counts();
    println!("{} coins in memory, {} runs, {} files", layers.young_coins, layers.runs, layers.segments);
    println!("{} bytes of memory for the files", store.resident_bytes());

    let statistics = store.statistics();
    println!("applying: {:?}", statistics.apply_time);
    println!("waiting for the disk: {:?}", statistics.read_wall_time);
    println!("read for blocks: {} bytes", store.read_bytes().lookup_bytes);
}
```

If waiting for the disk is most of the time, [read ahead](read-ahead.md). If `reads_on_demand` grows, the coins were not asked in time.

## The maintenance

It runs on threads of its own, and the thread that applies blocks waits for them only when it writes faster than they merge: `statistics().maintenance_waits` says how long it did, and for what. Three calls are for the moments you choose:

- `maintain` takes what the thread has finished. Call it while you wait for a block.
- `checkpoint` runs a round now, and waits for it: before you stop, for instance.
- `wait_for_maintenance` waits for the round in progress.
