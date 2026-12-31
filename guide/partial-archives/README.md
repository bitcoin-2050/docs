<!-- title: Share the Bitcoin block history between nodes, in Rust -->
<!-- description: bitcoin2050-partial-archives is a rule in Rust for Bitcoin nodes to keep a part of the old blocks each, tell their peers which, and notice the rare ones. -->
# partial-archives

The Bitcoin chain weighs close to 800 GB, so many nodes delete the old blocks. `bitcoin2050-partial-archives` is a rule to share them: each node keeps a part, and enough of them together keep the whole chain. How many are enough is [below](how-it-works.md#how-many-nodes-it-takes).

Use it when you write a node, or any program that keeps old blocks and cannot keep them all. It opens no connection and no file: it takes numbers and bytes, and gives decisions.

## Install

```sh
cargo add bitcoin2050-partial-archives
```

You need Rust 1.89 or later, and nothing else.

## What you can do

| Page | For |
| --- | --- |
| [Know which blocks to keep](which-blocks-to-keep.md) | from a class to its heights |
| [Tell your peers](tell-your-peers.md) | what you have, and what they have |
| [Save a part about to be lost](save-a-rare-part.md) | when too few nodes keep it |

## Limits

- It does not fetch, store or serve the blocks. For the messages, see [`p2p`](../p2p/README.md); to store them in fewer bytes, [`block-codec`](../block-codec/README.md).
- It does not prove that a peer keeps what it sent you: a peer can fetch a block elsewhere and pass it on.
- It is a rule of this project, not a standard. A node that does not know it ignores the announcement, if it speaks the version 70017 of the protocol or a later one: see [Tell your peers](tell-your-peers.md).

## The rest

- [How it works](how-it-works.md): the units, the classes, the bytes, what peers can try, and the errors.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-partial-archives).
- The code is on [GitHub](https://github.com/bitcoin-2050/partial-archives), under the Apache License 2.0. Its README has the size of a part.
