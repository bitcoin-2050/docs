<!-- title: Decode Bitcoin blocks in Rust: bitcoin2050-primitives -->
<!-- description: bitcoin2050-primitives decodes Bitcoin blocks, transactions and addresses in Rust, and writes them back to the same bytes, with no dependency. -->
# primitives

Bitcoin moves around as raw bytes: a block from a peer, a transaction from a wallet, a file on disk. `bitcoin2050-primitives` turns those bytes into Rust types you can read, and back into the same bytes.

Use it when you write a block explorer, a wallet, an indexer, a node, or a script that answers one question about the chain. It needs no node, no network, and no other crate.

## Install

```sh
cargo add bitcoin2050-primitives
```

You need Rust 1.89 or later, and nothing else.

## What you can do

| Page | For |
| --- | --- |
| [Read a block](read-a-block.md) | its header, its transactions, its size |
| [See who a transaction pays](payments.md) | amounts and addresses |
| [Check an address](addresses.md) | before you pay it, or to write one |
| [Read a lot of blocks](many-blocks.md) | without copying anything |
| [Write a transaction](write.md) | change it, encode it, know its size |
| [Hashes and Merkle roots](hashes.md) | txids, block hashes, SHA-256 |
| [Read bytes of your own](your-own-bytes.md) | another format made of the same pieces |

## Limits

It checks no signature, no script and no rule of Bitcoin: a block that decodes can still be invalid. An amount can even be negative, for the bytes can say so. For the rules, take [`consensus`](../consensus/README.md) for headers, [`script`](../script/README.md) for inputs, and [`validation`](../validation/README.md) for whole blocks.

It does not connect to a node, and reads no file by itself.

## The rest

- [How it works](how-it-works.md): the formats, what is accepted and what is refused.
- [Bytes from strangers](safety.md): what a hostile block cannot do.
- [Errors](errors.md): each one, and its position.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-primitives).
- The code is on [GitHub](https://github.com/bitcoin-2050/primitives), under the Apache License 2.0. Its README has the speed, measured against other crates.
