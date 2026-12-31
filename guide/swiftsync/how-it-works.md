<!-- title: How SwiftSync validates Bitcoin blocks without a UTXO set -->
<!-- description: The two sums of SwiftSync, why a lie leaves them different, what the hints say, the three draft BIPs, and how bitcoin2050-swiftsync is tested. -->
# How it works

## Two sums

Every coin is made once and spent once at most. So the outputs that were spent and the coins that were spent are the same list, in another order. SwiftSync compares the two without keeping either:

- each output of each block has a hint. **Still unspent at the end**: it is kept, it is part of the final set. **Spent**: its hash is added to a first sum;
- each input spends a coin, which a peer gives. Its hash is added to a second sum.

After the last block both sums are equal, or somebody lied: a hint, a coin, or the chain itself. A sum does not care about the order, which is why the blocks can be done in any order.

## The secret

The hash of a coin starts with a salt of 64 random bytes, drawn at the start and shown to nobody. Whoever makes false coins cannot know their hashes, so they cannot choose lies that cancel out.

The hash covers all of the coin: its outpoint, its height, whether a coinbase made it, its amount and its script.

## What the sums do not see

Some cases balance and are still wrong. They are checked on each block: the first transaction spends nothing, a coin does not come from a later block, and a coin of the same block comes from a transaction before.

One needs the whole chain: two coinbases with the same name (BIP30). `first_repeated_coinbase` looks for them once the last block is done.

## The three drafts

| BIP | What it says | In the crate |
| --- | --- | --- |
| 455 | how to ask a peer for the coins a block spent | `GetSpentCoins`, `SpentCoinsMessage` |
| 456 | the hints file | `Hintsfile`, `HintsfileWriter`, `HintsfileGenerator` |
| 457 | the two sums | `apply_hints`, `Aggregates`, `CoinHasher` |

The crate is stricter than the drafts where they say nothing: every message and every file has one form only.

A hints file is `UTXO`, a version, a height, then one list for each block. A list is written in Elias-Fano: the low bits of each number, then the gaps between the high ones. It takes a few bits for each unspent output.

## How it is checked

- **A chain of 230 blocks made by a node**, with the undo records it wrote: accepted, with its final set.
- **Drawn chains**, validated in the usual way and in this one: the same answer, in any order of the blocks.
- **Lies of several kinds**: a coin changed, a hint moved, blocks swapped. Each is caught.
- **The vectors of BIP455**, and files compared with another implementation of BIP456.
- **Fuzz targets** for each format that comes from outside.
