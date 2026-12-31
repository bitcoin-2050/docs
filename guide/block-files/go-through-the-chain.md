<!-- title: Iterate over every Bitcoin block from blk files in Rust -->
<!-- description: Scan the blocks directory of a Bitcoin node in Rust, rebuild the order of the chain, read each block, and see stale blocks and the holes of a pruned node. -->
# Go through the chain

This prints every block of a node, in the order of the chain, with its height. The node can be running.

**Not checked here:** the blocks. Whoever can write in the directory can put any block there.

```rust
use std::path::Path;

use bitcoin2050_block_files::{NetworkMagic, NodeChain};

/// Prints each block of `folder` with its height, and returns how many there are.
fn go_through(folder: &Path) -> Result<usize, Box<dyn std::error::Error>> {
    let chain = NodeChain::open(folder, NetworkMagic::MAINNET)?;
    let mut reader = chain.reader();
    let mut count = 0;
    for (height, block) in chain.blocks() {
        let transaction_count = reader.read_block(block)?.decode()?.transactions.len();
        println!("{height} {}: {transaction_count} transactions", block.block_hash);
        count += 1;
    }
    Ok(count)
}

fn main() {
    // Yours is in the directory of your node: /home/me/.bitcoin/blocks.
    match go_through(Path::new("blocks")) {
        Ok(count) => println!("{count} blocks"),
        Err(error) => println!("{error}"),
    }
}
```

`NodeChain::open` reads the header of every block, puts them in the order of the chain, and refuses a folder that does not hold it whole: no block file, the files of another network, a damaged file, a missing part. The error says which.

`chain.missing_file_numbers()` gives the numbers that no file has, before the last one. A node that prunes leaves some, and its chain may still be whole. If yours keeps every block, a file is missing: refuse the folder.

`find` gives a block by its hash, with its height, and `block_at` a block by its height. `blocks` goes both ways: `chain.blocks().rev()` starts from the last one.

`read_block` gives the raw bytes of the block, without the mask, in `bytes`. `decode` reads them in place, as a `BlockView` of [`primitives`](../primitives/many-blocks.md). If you want nothing but the bytes, do not call it: it is most of the work.

## One piece, or several

A node that deletes its old blocks, a missing file, or a header that was damaged leaves a hole. Ask for the pieces then, each a segment of the chain:

```rust
use std::path::Path;

use bitcoin2050_block_files::{
    BlockDirectory, BlockReader, FileEnd, NetworkMagic, order_by_header_links,
};

/// Prints each block of `blocks` in order, and returns how many there are in each piece.
fn go_through_the_pieces(blocks: &Path) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
    let directory = BlockDirectory::open(blocks, NetworkMagic::MAINNET)?;

    // First the headers, to learn where each block is and which one follows which.
    let mut found = Vec::new();
    for file in directory.scan_all_files() {
        if let FileEnd::Damaged(error) = file.scan.end {
            eprintln!("some blocks are missing: {error}");
        }
        found.extend(file.scan.blocks);
    }
    let order = order_by_header_links(found);

    // Then the blocks themselves.
    let mut reader = BlockReader::new(&directory);
    for block in order.segments.iter().flat_map(|segment| &segment.blocks) {
        let transaction_count = reader.read_block(block)?.decode()?.transactions.len();
        println!("{}: {transaction_count} transactions", block.block_hash);
    }
    Ok(order.segments.iter().map(|segment| segment.blocks.len()).collect())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pieces = go_through_the_pieces(Path::new("blocks"))?;
    println!("in {} pieces: {pieces:?}", pieces.len());
    Ok(())
}
```

The files say no height: only a chain that starts at the first block tells where it is. See [Read a damaged file](damaged-files.md).

## The blocks that lost

Two miners sometimes find a block at the same height. A node that received both keeps both in its files, and only one is on the chain:

```rust
use bitcoin2050_block_files::ChainOrder;

fn print_the_others(order: &ChainOrder) {
    for block in &order.stale_blocks {
        println!("{} is on no chain", block.block_hash);
    }
    for block in &order.duplicate_blocks {
        println!("{} is there twice", block.block_hash);
    }
}
```

## On several threads

Scanning and reading are independent for each file. `scan_one_file` scans one, and a `BlockReader` belongs to one thread: make one for each. Then give all the scans to `without_older_writing`, which sets aside the blocks that a killed node left behind: `scan_all_files` does it for you, `scan_one_file` cannot. The order needs the blocks of all the files.

## Other networks

`NetworkMagic` has a constant for mainnet, testnet3, testnet4, the default signet and regtest. For a signet of your own, the four bytes depend on its challenge: give them to `NetworkMagic::from_bytes`.
