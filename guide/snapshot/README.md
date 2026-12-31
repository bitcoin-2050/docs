<!-- title: Read a Bitcoin UTXO snapshot in Rust: bitcoin2050-snapshot -->
<!-- description: bitcoin2050-snapshot reads, checks and writes the dumptxoutset file of a Bitcoin node in Rust: every unspent coin at one block, hashed and verified. -->
# snapshot

A Bitcoin node can write all the coins that nobody has spent yet into one file: a snapshot. With it you know the state of the whole network at one block, without reading all the blocks since 2009. `bitcoin2050-snapshot` reads these files, checks that they are true, and writes them.

Use it to count what exists, to find the coins of a list of addresses, to start a node or a wallet server in minutes, or to check a file that somebody gave you.

## Install

```sh
cargo add bitcoin2050-snapshot
```

You need Rust 1.89 or later, and a C compiler for libsecp256k1, which some old scripts need. To make a snapshot, ask your node: `dumptxoutset utxo.dat latest`. Its answer says where the file is.

## What you can do

| Page | For |
| --- | --- |
| [Go through every coin](read-the-coins.md) | count, add up, look for an address |
| [Check a snapshot](check-a-snapshot.md) | before you believe a file |
| [Load it into a store](load-into-a-store.md) | start from it, then follow the chain |
| [Write a snapshot](write-a-snapshot.md) | a file in the format of nodes |

## Limits

- It does not ask a node for the file, and does not download one.
- It does not know the blocks. A snapshot says which coins exist, not how they came to exist: for that, see [`validation`](../validation/README.md).
- It finds no coin by itself: the file has no index. To look coins up, load it into a store.

## The rest

- [How it works](how-it-works.md): the format of the file, and the hash of a set.
- [Files from strangers](safety.md): what a false snapshot can do to you.
- [Errors](errors.md): each with its place in the file.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-snapshot).
- The code is on [GitHub](https://github.com/bitcoin-2050/snapshot), under the AGPL-3.0 or later.
