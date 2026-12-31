<!-- title: Build a Bitcoin block template in Rust: block-template -->
<!-- description: bitcoin2050-block-template makes the next Bitcoin block to mine in Rust: the transactions that pay the most, a coinbase, a header, all checked as nodes do. -->
# block-template

`bitcoin2050-block-template` makes the next block to mine. It chooses the transactions that pay the most, builds the block around them, and checks it as nodes will, so that a miner does not work for nothing on a block that they would refuse.

Use it to write a node, a pool or a simulator. You bring the chain and the transactions that wait. What is left is mining: a Merkle root and a nonce.

## Install

```sh
cargo add bitcoin2050-block-template bitcoin2050-consensus bitcoin2050-script bitcoin2050-validation
cargo add bitcoin2050-primitives bitcoin2050-utxo-store bitcoin2050-mempool-cluster
```

You need Rust 1.89 or later, and a C compiler for libsecp256k1. The pages below use all seven: the second line is for a chain and a mempool of your own.

## What you can do

| Page | For |
| --- | --- |
| [Build the next block](next-block.md) | on your chain, with or without transactions |
| [Keep the waiting transactions](waiting-transactions.md) | in the order to mine them, ready at any moment |
| [Mine it](mine-it.md) | your own coinbase, the Merkle root, the nonce |
| [Answer getblocktemplate](getblocktemplate.md) | the JSON that mining software reads |
| [Check a block before it is mined](check-a-proposal.md) | one that somebody else built |

## Limits

- It does not decide what enters the mempool. It takes what you give it, and **one invalid transaction is enough to get no template at all**.
- It does not follow the chain. You tell it what the last block is, and which coins are unspent: it believes you.
- It does not mine, and talks to nobody.
- It does not sign the blocks of a signet, and does not look at their signature.
- A block commits to its witnesses. On a chain of yours where segwit is not active yet, its coinbase has no witness, which the older rules would refuse.

## The rest

- [How it works](how-it-works.md): how transactions are chosen, and what is checked.
- [What can stop a miner](safety.md): no template, an old one, a coinbase that loses money.
- [Errors](errors.md): what each one means.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-block-template).
- The code is on [GitHub](https://github.com/bitcoin-2050/block-template), under the AGPL-3.0 or later.
