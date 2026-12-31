<!-- title: Read Bitcoin blk.dat files in Rust: bitcoin2050-block-files -->
<!-- description: bitcoin2050-block-files opens the blk*.dat files of a Bitcoin node in Rust, removes their mask and gives every block in the order of the chain. -->
# block-files

A Bitcoin node keeps the whole chain on your disk, in files named `blk00000.dat`, `blk00001.dat` and so on. `bitcoin2050-block-files` opens those files and gives you the blocks, first to last, and the coins that each of them spent.

You cannot just read them: the blocks are in the order they arrived, not in the order of the chain, and nodes installed since version 28.0 mask every byte, unless told not to. Use this crate when you want to go through the whole chain, to index it, count something or check a theory, without asking the node for each block. The node can be running or stopped: the files are only read.

## Install

```sh
cargo add bitcoin2050-block-files
```

You need Rust 1.89 or later, on Linux, macOS and Windows.

## What you can do

| Page | For |
| --- | --- |
| [Go through the chain](go-through-the-chain.md) | every block, in order |
| [Read the coins that a block spent](spent-coins.md) | its fees, and what each input was worth |
| [Read a damaged file](damaged-files.md) | what can be saved, and where the damage is |
| [Write block files](write-block-files.md) | a small chain for your tests |

## Limits

- It validates nothing. The chain it gives is the one with the most work in the files, by what the headers say. A block that the node refused may still be in its files, and seem to be the last one. To check the blocks, take [`validation`](../validation/README.md), which reads the same files.
- The files say no height. `NodeChain` counts from the first block of the network; in a folder that does not start there, nothing counts for you. The coinbase says the height too, but only since BIP34, block 227,931 of mainnet: before, the same bytes may mean something else.

## The rest

- [How it works](how-it-works.md): the format, the mask, the order, and what a hostile file cannot do.
- [Errors](errors.md): what each means, and what to do.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-block-files).
- The code is on [GitHub](https://github.com/bitcoin-2050/block-files), under the Apache License 2.0. Its README has the speed, measured against other crates.
