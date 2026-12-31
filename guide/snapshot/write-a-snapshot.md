<!-- title: Write a Bitcoin UTXO snapshot that nodes can load, in Rust -->
<!-- description: Export a set of Bitcoin coins from Rust as a UTXO snapshot, byte for byte as a node writes it, in one call or coin by coin for a set larger than memory. -->
# Write a snapshot

This writes the coins you have in the file format of a node, for a test or for another program.

**A node does not load any snapshot.** It accepts those of the few blocks whose hash it knows, the same as [here](check-a-snapshot.md), and refuses the others whatever they hold. For any other block, what you write is for programs that check it in another way.

The file is the one a node would write, byte for byte. The coins can be in any order:

```rust
use bitcoin2050_primitives::BlockHash;
use bitcoin2050_snapshot::{
    Coin, ExportError, Network, OutPoint, SnapshotCoin, SnapshotMetadata, write_sorted_snapshot,
};

fn main() -> Result<(), ExportError> {
    let mut coins = vec![SnapshotCoin {
        outpoint: OutPoint { txid: [7; 32], output_index: 0 },
        coin: Coin {
            height: 1,
            is_coinbase: true,
            amount_sats: 5_000_000_000,
            script_pubkey: vec![0x51].into(),
        },
    }];
    let metadata = SnapshotMetadata {
        network: Network::Regtest,
        base_block_hash: BlockHash::default(),
        coin_count: 1,
    };
    let file = write_sorted_snapshot(Vec::new(), &metadata, &mut coins)?;
    assert!(file.starts_with(b"utxo"));
    Ok(())
}
```

A coin that no reader would take is refused, so that what is written always reads back.

## More coins than your memory holds

Give them one by one to a `SnapshotWriter`, in the order of `compare_in_database_order`. Here a file is copied coin by coin, and the copy is the same to the byte:

```rust
use std::fs::File;

use bitcoin2050_snapshot::{ReadProgress, SnapshotCoin, SnapshotReader, SnapshotWriter};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut reader = SnapshotReader::open(File::open("utxo.dat")?)?;
    let mut writer = SnapshotWriter::new(Vec::new(), reader.metadata())?;
    let mut coin = SnapshotCoin::empty();
    while reader.read_coin(&mut coin)? == ReadProgress::CoinRead {
        writer.write_coin(&coin.outpoint, &coin.coin)?;
    }
    assert_eq!(writer.finish()?, std::fs::read("utxo.dat")?);
    Ok(())
}
```

`finish` checks that you wrote as many coins as you announced. Write to a new file and rename it at the end: a file that was cut says nothing of it until it is read.

## The hash of your set

To compare your coins with those of a node, you do not need to write a file. Give them to a `SetHasher`, in the same order, and compare with what the node answers to `gettxoutsetinfo`.
