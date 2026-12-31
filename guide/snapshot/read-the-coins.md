<!-- title: Parse a dumptxoutset file in Rust, one coin at a time -->
<!-- description: Go through every unspent coin of a Bitcoin UTXO snapshot in Rust with constant memory: count them, add up their value, or find those of an address. -->
# Go through every coin

This reads a snapshot from its first coin to its last, to count them, add them up, or find those of an address.

**Not checked here:** that the file is true. Anyone can write one: see [Check a snapshot](check-a-snapshot.md).

```rust
use std::fs::File;
use std::io::Read;

use bitcoin2050_snapshot::{ReadError, ReadProgress, SnapshotCoin, SnapshotReader};

/// How many coins the file holds, and what they are worth together.
fn count_and_total(snapshot: impl Read) -> Result<(u64, u64), ReadError> {
    let mut reader = SnapshotReader::open(snapshot)?;
    let (mut coin_count, mut total_sats) = (0, 0_u64);
    let mut coin = SnapshotCoin::empty();
    while reader.read_coin(&mut coin)? == ReadProgress::CoinRead {
        coin_count += 1;
        // A false file can hold more than exists: do not let the sum wrap.
        total_sats = total_sats.saturating_add(coin.coin.amount_sats);
    }
    Ok((coin_count, total_sats))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (coin_count, total_sats) = count_and_total(File::open("utxo.dat")?)?;
    println!("{coin_count} coins, worth {total_sats} satoshis, says the file");
    Ok(())
}
```

The memory used does not grow with the file. `coin` is filled again at each turn: clone what you want to keep. Give the file as it is, without a `BufReader`: the reader takes 4 MiB at a time.

## Find the coins of an address

An address stands for a script. Turn yours into scripts once, then compare:

```rust
use std::collections::HashSet;
use std::io::Read;

use bitcoin2050_primitives::address::{AddressPrefixes, decode_destination};
use bitcoin2050_snapshot::{ReadProgress, SnapshotCoin, SnapshotReader};

/// The coins that pay one of `addresses`.
fn coins_of(
    snapshot: impl Read,
    addresses: &[&str],
) -> Result<Vec<SnapshotCoin>, Box<dyn std::error::Error>> {
    let mut scripts = HashSet::new();
    for address in addresses {
        scripts.insert(decode_destination(address, &AddressPrefixes::MAINNET)?.script_pubkey());
    }
    let mut found = Vec::new();
    let mut reader = SnapshotReader::open(snapshot)?;
    let mut coin = SnapshotCoin::empty();
    while reader.read_coin(&mut coin)? == ReadProgress::CoinRead {
        if scripts.contains(coin.coin.script_pubkey.as_slice()) {
            found.push(coin.clone());
        }
    }
    Ok(found)
}
```

A thousand addresses take hardly more time than one.

## Read to the end

Go on until `AllCoinsRead`: only then do you know that nothing was missing, and that nothing follows.
