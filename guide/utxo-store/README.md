<!-- title: Bitcoin UTXO set on disk in Rust: bitcoin2050-utxo-store -->
<!-- description: bitcoin2050-utxo-store keeps the unspent coins of Bitcoin on disk in Rust: apply a block, undo it, find any coin, and open again after a crash. -->
# utxo-store

To know whether a Bitcoin payment is possible, you need the coins nobody has spent yet: about 160 million of them. `bitcoin2050-utxo-store` keeps them on your disk, finds any of them, and follows the chain block after block.

Use it when you write a node, a wallet server, an explorer, or a tool that needs the balance of the whole network at a given block.

It is made for a set larger than the memory you give it, that changes at each block. A smaller one fits in its cache: a million coins do in the 64 MiB it takes by default.

## Install

```sh
cargo add bitcoin2050-utxo-store
```

It runs on Linux, macOS and Windows. You need Rust 1.89 or later, and a solid-state drive for the whole of mainnet.

## What you can do

| Page | For |
| --- | --- |
| [Apply and undo blocks](apply-and-undo.md) | the usual case: follow the chain |
| [Open it again](open-again.md) | after a stop, or a crash |
| [Load a whole set](load-a-whole-set.md) | start from a snapshot |
| [Go through every coin](every-coin.md) | count, add up, make an index |
| [Read the next blocks ahead](read-ahead.md) | wait less for the disk |
| [Put a cache in front](cache-in-front.md) | a node that catches up on years of blocks |
| [Tune it and watch it](tune-and-watch.md) | options, sizes, times |

## Limits

- Of the rules of Bitcoin it applies three: a coin must exist to be spent, a new coin must not replace one that is there (BIP30), and none is worth more than 21 million. It does not check the signatures, the sums of amounts, nor the hundred blocks that a coinbase must wait. Give it blocks you have validated: [`validation`](../validation/coins-on-disk.md) does both together.
- It does not find coins by address. A coin is found by the transaction that made it and its position there. For addresses, go through every coin and make an index of your own.
- It keeps no block, and no history: only the coins as they are now. What undoing a block needs is given to you, and yours to keep.
- One process at a time opens a directory to write in it. Several can read one together, with `ReadOnlyStore`, when none writes in it.

## The rest

- [How it works](how-it-works.md): memory, pages, runs, and what a crash leaves.
- [Your files](safety.md): damage, copies, and the mask.
- [Errors](errors.md): which ones stop the store.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-utxo-store).
- The code is on [GitHub](https://github.com/bitcoin-2050/utxo-store), under the AGPL-3.0 or later. Its README compares it with other stores.
