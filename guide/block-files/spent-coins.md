<!-- title: Read Bitcoin rev.dat undo files in Rust: spent coins and fees -->
<!-- description: Read the rev*.dat undo files of a Bitcoin node in Rust: the amount, the script and the height of each coin a block spent, to compute its fees without an index. -->
# Read the coins that a block spent

A block names the coins it spends: a transaction, and the number of one of its outputs. It does not say what they hold. The node keeps that apart, in the files `rev00000.dat`, `rev00001.dat` and so on, to be able to take a block back.

With them you know the fees of a block, or who was paid before, without looking up a single transaction. Reading them takes a feature:

```sh
cargo add bitcoin2050-block-files --features spent-coins
```

```rust
use std::path::Path;

use bitcoin2050_block_files::{
    BlockDirectory, BlockReader, IndexedBlock, NetworkMagic, UndoReader, order_by_header_links,
};

/// What the transactions of `block` spend and do not give back.
fn fees_sats(
    blocks: &mut BlockReader,
    undos: &mut UndoReader,
    block: &IndexedBlock,
) -> Result<i64, Box<dyn std::error::Error>> {
    // One list for each transaction but the first, and in it one coin for each input.
    let coins = undos.read_undo(block)?.decode()?;
    let mut fees_sats = 0;
    for coin in coins.iter().flatten() {
        fees_sats += i64::try_from(coin.amount_sats)?;
    }
    // The first transaction takes the fees, and spends nothing.
    for transaction in blocks.read_block(block)?.decode()?.transactions.iter().skip(1) {
        for output in transaction.outputs() {
            fees_sats -= output.value().0;
        }
    }
    Ok(fees_sats)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Yours is in the directory of your node: /home/me/.bitcoin/blocks.
    let directory = BlockDirectory::open(Path::new("blocks"), NetworkMagic::MAINNET)?;
    let files = directory.scan_all_files().into_iter();
    let order = order_by_header_links(files.flat_map(|file| file.scan.blocks).collect());

    let mut blocks = BlockReader::new(&directory);
    let mut undos = UndoReader::new(&directory);
    for block in order.segments.iter().flat_map(|segment| &segment.blocks) {
        println!("{}: {} satoshis", block.block_hash, fees_sats(&mut blocks, &mut undos, block)?);
    }
    Ok(())
}
```

The feature is for `decode`. It brings the curve of Bitcoin, and needs a C compiler: a node keeps an old public key by one of its two coordinates, and the other is computed again. Without the feature, `read_undo` still gives the bytes, with their checksum compared.

## What a coin says

| Field | What it is |
| --- | --- |
| `amount_sats` | its amount |
| `script_pubkey` | the script that locked it |
| `height` | the height of the block that created it |
| `is_coinbase` | whether the first transaction of that block did |

It does not say which output it was: the input of the block says it. A node older than version 0.15 did not always know the height, and then wrote 0.

## Which record is that of a block

Nothing in the files says it: the node keeps that in a database, which only one program can open. But each record ends with a checksum, and that checksum covers the hash of the block before. So the crate can find the record of a block, and a record damaged on the disk is not given.

A node writes the records in the order in which it adds the blocks to its chain. Go through the chain in that order: the next record is then the right one, and each block costs one checksum. In another order, the crate tries the records of the file that have as many transactions.

## When there is no record

`UndoErrorKind::NoRecord` is normal for two kinds of blocks: [those that lost](go-through-the-chain.md), and the last ones of a node that is running, which it has received and not yet added to its chain. For any other, the record is damaged, or the file was cut.

The first block of the chain spends nothing. No node writes a record for it, and the crate gives an empty one.
