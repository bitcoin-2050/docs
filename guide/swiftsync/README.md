<!-- title: SwiftSync in Rust (BIP455, 456, 457): bitcoin2050-swiftsync -->
<!-- description: bitcoin2050-swiftsync checks the history of Bitcoin in any order on many threads, without a set of coins, as the draft BIP455, BIP456 and BIP457 say. -->
# swiftsync

A Bitcoin node checks all the blocks since 2009 one after the other, because each input spends a coin that an earlier block created. SwiftSync removes this order: the blocks are checked in any order, on as many threads as you have, without a set of coins, and a last comparison says whether each coin spent had been created, and was spent once. `bitcoin2050-swiftsync` does it, as BIP455, BIP456 and BIP457 describe it.

Use it when you write a node or a tool that has the whole history to check, when you serve the coins that blocks spent, or when you want to make a hints file from your own node.

**The three BIPs are drafts.** The crate follows them as they were on 7 December 2026 ([pull request 2152](https://github.com/bitcoin/bips/pull/2152), commit `73d7c70`). If they change, the bytes change, and so will the version of the crate.

## Install

```sh
cargo add bitcoin2050-swiftsync
```

It runs on Linux, macOS and Windows. You need Rust 1.89 or later, and a C compiler for libsecp256k1, which some old scripts need.

## What you can do

| Page | For |
| --- | --- |
| [Check a chain](check-a-chain.md) | the whole of it, in any order |
| [Make a hints file](make-a-hints-file.md) | from a chain you validated |
| [Ask for coins, and answer](ask-and-answer.md) | the two messages between peers |
| [Read the undo records of a node](undo-records.md) | the coins each block spent |

## Limits

- It opens no connection, reads no file of a node by itself, and runs no script.
- It checks where the coins come from, and nothing else. The scripts, the amounts, the maturity of the coinbases and the work of the headers are yours, on each block, with the coins it gives you back. [`validation`](../validation/README.md) and [`script`](../script/README.md) have those rules.
- It does not follow a chain after the height of the hints: put the final set in a store, for instance [`utxo-store`](../utxo-store/README.md), and go on from there.
- When the answer is no, it cannot say who lied: see [How it works](how-it-works.md).

## The rest

- [How it works](how-it-works.md): two sums, a secret, and the formats.
- [Lies, and the salt](safety.md): why nothing has to be trusted.
- [Errors](errors.md): which ones say that the chain is wrong, and which do not.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-swiftsync).
- The code is on [GitHub](https://github.com/bitcoin-2050/swiftsync), under the AGPL-3.0 or later.
