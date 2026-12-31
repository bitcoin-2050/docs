<!-- title: Validate Bitcoin blocks in Rust: bitcoin2050-validation -->
<!-- description: bitcoin2050-validation applies the rules of Bitcoin to whole blocks and whole chains in Rust, on all cores, and keeps the coins they leave. -->
# validation

Is this block valid? `bitcoin2050-validation` applies the rules of Bitcoin to whole blocks and to whole chains, on all the cores of your machine, and keeps the coins they leave.

Use it when you do not want to trust somebody else's node: to write your own, to check a chain, to know why a block was refused. Blocks are checked and verified in any order, by all the threads, and connected one after the other: the answer is always the one a single thread would give.

## Install

```sh
cargo add bitcoin2050-validation bitcoin2050-consensus bitcoin2050-block-files bitcoin2050-utxo-store
```

You need Rust 1.89 or later, and a C compiler for libsecp256k1.

## What you can do

| Page | For |
| --- | --- |
| [Validate the chain of a node](from-files.md) | from the block files to the coins, in one call |
| [Validate a few blocks](a-few-blocks.md) | blocks you have in memory |
| [Follow a chain](follow-a-chain.md) | blocks that come in batches, from peers for instance |
| [Undo blocks](reorganisations.md) | when the chain takes another way |
| [Check a block just received](a-received-block.md) | before you relay it |
| [Keep the coins on disk](coins-on-disk.md) | when they do not fit in memory |
| [Apply the rules left to you](what-is-left.md) | the difficulty, the times, the heights |

## Limits

- It finds the chain with the most work in the files of a node. When you bring the blocks yourself, you choose the chain.
- `validate_sequentially` and `validate_in_pipeline` do not check what depends on the headers before: see [Apply the rules left to you](what-is-left.md). **A chain is not valid without them.**
- It connects to nobody, and does not judge transactions that wait for a block.
- A `ChainValidator` only goes forward: to follow another branch, [undo blocks](reorganisations.md) and open another one.

## The rest

- [How it works](how-it-works.md): four stages, and what makes many threads give the answer of one.
- [Blocks from strangers](safety.md): memory, faults, and copies that were tampered with.
- [Errors](errors.md): every reason a block is refused for.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-validation).
- The code is on [GitHub](https://github.com/bitcoin-2050/validation), under the AGPL-3.0 or later.
