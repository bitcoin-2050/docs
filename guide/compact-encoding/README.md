<!-- title: Encode Bitcoin amounts and scripts in few bytes, in Rust -->
<!-- description: bitcoin2050-compact-encoding writes the numbers, amounts and output scripts of Bitcoin in few bytes in Rust: for an index, a cache or a file format of yours. -->
# compact-encoding

Bitcoin data is full of numbers, amounts and scripts that take more room than they need. `bitcoin2050-compact-encoding` writes them in few bytes, and gives them back exactly. Use it to store or send your own data: an index, a cache, a file format.

## Install

```sh
cargo add bitcoin2050-compact-encoding bitcoin2050-primitives
```

You need Rust 1.89 or later. To read the scripts of the files of a node, add the option `node-scripts`, which needs a C compiler for libsecp256k1:

```sh
cargo add bitcoin2050-compact-encoding --features node-scripts
```

## What you can do

| Page | For |
| --- | --- |
| [Write numbers and amounts](numbers-and-amounts.md) | one byte where a transaction takes eight |
| [Write a script](scripts.md) | a code, and the hash or the key |
| [Write many values](many-values.md) | a format of your own, ready for a compressor |
| [Read the files of a node](files-of-a-node.md) | its other way to write the same things |

## Limits

- It compresses nothing by itself. Give the result to [`zstd`](../zstd/README.md) if you want it smaller still.
- It does not check that a key or a script is valid, nor that an amount exists.
- It has no checksum: add one if your data goes to a disk.

To pack whole blocks, take [`block-codec`](../block-codec/README.md), which is built on this crate.

## The rest

- [How it works](how-it-works.md): each encoding, and what a hostile input can do.
- [Errors](errors.md).
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-compact-encoding).
- The code is on [GitHub](https://github.com/bitcoin-2050/compact-encoding), under the Apache License 2.0.
