<!-- title: Verify a Bitcoin UTXO snapshot before trusting it, in Rust -->
<!-- description: Check in Rust that a Bitcoin UTXO snapshot is true: compute the hash of its coins and compare it with the one that nodes know, or that your node gave. -->
# Check a snapshot

Anyone can write a file. A snapshot is true when the hash of its coins is the one that nodes know for its block. The crate has those of a few blocks of mainnet, testnet3, testnet4, signet and regtest. Nodes know no hash for the snapshot that yours made with `latest`: for that one, see [Another block](#another-block).

```rust
use std::fs::File;

use bitcoin2050_snapshot::{SnapshotReader, pinned_anchor, verify_snapshot};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let metadata = *SnapshotReader::open(File::open("utxo.dat")?)?.metadata();
    let Some(anchor) = pinned_anchor(metadata.network, &metadata.base_block_hash) else {
        println!("nodes know no hash for the block of this snapshot");
        return Ok(());
    };
    let verified = verify_snapshot(File::open("utxo.dat")?, &anchor)?;
    println!("{} coins, all true", verified.metadata().coin_count);
    Ok(())
}
```

`verify_snapshot` keeps no coin: a hostile file, whatever its size, costs you a few megabytes of memory, and nothing on the disk.

## The blocks that are known

| Network | Heights |
| --- | --- |
| Mainnet | 840,000, 880,000, 910,000, 935,000 and 965,000 |
| Testnet3 | 2,500,000, 4,840,000 and 5,125,000 |
| Testnet4 | 90,000, 120,000 and 150,000 |
| Signet | 160,000, 290,000 and 320,000 |
| Regtest | 110, 200 and 299 |

`pinned_anchors` gives them for a network.

## Another block

A node you trust gives the hash with the snapshot: `dumptxoutset` shows it as `txoutset_hash`. Say that you vouch for it. The file of this example is in [`examples-check`](https://github.com/bitcoin-2050/docs/tree/main/examples-check):

```rust
use bitcoin2050_snapshot::{Network, SnapshotAnchor, UtxoSetHash, verify_snapshot};

/// The coins after block 114 of a test chain, with the values that our own node gave.
fn anchor() -> Result<SnapshotAnchor, Box<dyn std::error::Error>> {
    Ok(SnapshotAnchor::from_trusted_values(
        Network::Regtest,
        114,
        "552b2a9fbb00b5ddd353bda64b905adaff60ae37ccbf5587cf9a6e19a0607e82".parse()?,
        UtxoSetHash::from_display_hex(
            "8745328347f9286e0ae0267cd38503a34115d2c325d5754bd111a6d3453a84ed",
        )?,
    ))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = std::fs::read("utxo.dat")?;
    let verified = verify_snapshot(file.as_slice(), &anchor()?)?;
    println!("{} coins, all true", verified.metadata().coin_count);

    // One bit changed in the last coin: refused.
    if let Some(last) = file.last_mut() {
        *last ^= 1;
    }
    assert!(verify_snapshot(file.as_slice(), &anchor()?).is_err());
    Ok(())
}
```

The hash must not come from the one who gave you the file: that would prove nothing. Take it from your own node.

## What is checked

The network and the block, then each coin: not made after the block, not worth more than 21 million, not twice there. Then the hash of them all. One satoshi changed anywhere, and the hash is another one.
