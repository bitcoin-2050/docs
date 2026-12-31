<!-- title: Compress Bitcoin blocks in Rust: bitcoin2050-block-codec -->
<!-- description: bitcoin2050-block-codec makes a Bitcoin block smaller than zstd alone in Rust, and gives the exact same bytes back: for a node, an explorer or an archive. -->
# block-codec

`bitcoin2050-block-codec` makes a Bitcoin block smaller, and gives the exact same block back. Use it when you keep many blocks: a node, an explorer, an indexer, an archive.

A block repeats itself in ways a general compressor does not see: the opcodes around each address, the frame around each signature, the txids of transactions it already holds. Most of its transactions have the same shape too. This crate writes each shape once, then only what differs, sorted by kind, and compresses with zstd what can still shrink.

Reading a block back is then a copy more than a computation. Many blocks come back faster than with zstd alone; one whose transactions mostly spend each other can take longer.

## Install

```sh
cargo add bitcoin2050-block-codec
```

You need Rust 1.89 or later. zstd is [`zstd`](../zstd/README.md), in Rust too: no C compiler.

## What you can do

| Page | For |
| --- | --- |
| [Store a block](store-a-block.md) | one call to write, one to read |
| [Use your own compressor](your-own-compressor.md) | only the packing, without zstd |
| [Keep the whole chain](whole-chain.md) | replace the txids of earlier blocks by a position |

## Limits

- It checks no rule of Bitcoin: a packed block is as valid as the one it came from. For that, take [`validation`](../validation/README.md).
- It writes no file, and keeps no index of your blocks.
- It has nothing to do with the "compact blocks" that nodes send each other (BIP152), which leave transactions out: here nothing is missing.

## The rest

- [How it works](how-it-works.md): what is removed, the formats, and the limits.
- [Errors](errors.md): what a damaged record says, and what to do.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-block-codec).
- The code is on [GitHub](https://github.com/bitcoin-2050/block-codec), under the Apache License 2.0. Its README compares it with zstd alone.
