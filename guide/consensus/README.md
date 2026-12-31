<!-- title: Check Bitcoin block headers in Rust: bitcoin2050-consensus -->
<!-- description: bitcoin2050-consensus checks a Bitcoin block header against every rule of the network in Rust, and gives the difficulty, the subsidy and lock times. -->
# consensus

Is this block header valid? `bitcoin2050-consensus` checks it against every rule of the network, and tells you which one it breaks.

Use it when you receive headers from people you do not know: a node, a light wallet, a bridge. It also gives the difficulty of the next block, and the new coins a miner may claim, on mainnet, testnet3, testnet4, signet and regtest.

## Install

```sh
cargo add bitcoin2050-consensus bitcoin2050-primitives
```

`bitcoin2050-primitives` decodes the headers. You need Rust 1.89 or later.

## What you can do

| Page | For |
| --- | --- |
| [Check a header](check-a-header.md) | before you accept it in your chain |
| [Know why a header is refused](why-refused.md) | the rule, and whether to ask again later |
| [Compute the difficulty](difficulty.md) | the target of a block, and that of the next one |
| [Know what a block may create](subsidy.md) | the subsidy, at any height |
| [Check the place of a block](place-of-a-block.md) | lock times, and the height in the coinbase |
| [Know a network](networks.md) | ports, seeds, first block, activation heights |

## Limits

The link to the header before is yours to compare: `check_header` does not look at `previous_block_hash`.

It runs no script, checks no signature and follows no coin: a block with a valid header can still be invalid. For the whole block, take [`validation`](../validation/README.md).

To choose between two chains, add up their work with `ChainWork` of [`primitives`](../primitives/README.md): the one with the most wins. The signature that the blocks of a signet carry (BIP325) is checked by `validation` too: this crate gives the script they must satisfy.

It reads no file, no network and no clock. You give it what it needs, and the same question always gets the same answer.

## The rest

- [How it works](how-it-works.md): the order of the rules, and how the crate is checked.
- [Headers from strangers](safety.md): what a valid header does not prove.
- [Errors](errors.md): every rule, with the reason nodes give.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-consensus).
- The code is on [GitHub](https://github.com/bitcoin-2050/consensus), under the AGPL-3.0 or later.
