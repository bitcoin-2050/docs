<!-- title: Order Bitcoin transactions by fee: bitcoin2050-mempool-cluster -->
<!-- description: bitcoin2050-mempool-cluster finds the order of dependent Bitcoin transactions that earns a miner the most, in Rust: cluster linearization, chunks, diagrams. -->
# mempool-cluster

`bitcoin2050-mempool-cluster` takes a group of waiting transactions that depend on each other, and finds the order that earns a miner the most.

Taking the best paid first is not enough: a child that pays well cannot be mined before its parent that pays nothing. Use it when you build block templates, decide what to drop from a full mempool, estimate fees, or want to know what a transaction really pays once its parents are counted.

Such a group is a **cluster**: transactions linked by who spends whom, directly or not.

## Install

```sh
cargo add bitcoin2050-mempool-cluster
```

You need Rust 1.89 or later. It brings nothing else with it.

## What you can do

| Page | For |
| --- | --- |
| [Find the best order](best-order.md) | what to mine first, what goes together, what each one really pays |
| [Compare two versions](compare.md) | whether a replacement is worth it |

## Limits

- It is not a mempool. It reads no transaction: you give the fees and the weights, and say who depends on whom. To keep thousands of transactions in order as they come and go, take [`block-template`](../block-template/README.md), which is built on this crate.
- It takes 64 transactions at most in a cluster, as nodes do.
- It does not promise the best order for a cluster made to be costly: that one gets a good order, and says so.
- `fill_block` takes from the best paid down. That is right for a block, where each transaction is small beside the room. To load a truck with a few large things, another choice may bring more.

## The rest

- [How it works](how-it-works.md): the method, its cost, and the errors.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-mempool-cluster).
- The code is on [GitHub](https://github.com/bitcoin-2050/mempool-cluster), under the Apache License 2.0. Its README has the speeds.
