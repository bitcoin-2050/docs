<!-- title: What a valid Bitcoin header does not prove -->
<!-- description: What a valid Bitcoin header proves and what it does not, and how to receive headers from peers you do not trust, with bitcoin2050-consensus. -->
# Headers from strangers

## What the crate guarantees

Whatever the header, the answer is a verdict or an error, not a panic, and the work it takes has a bound. It has no state: what you asked before changes nothing to the next answer.

## What a valid header does not prove

- **That the block is valid.** The header says nothing of the transactions, of the coins or of the scripts.
- **That its chain is the one of the network.** Anyone can mine a chain of their own from an old block, at the low difficulty of that time. Each of its headers is valid. What tells the real chain is its total work.

So, before you keep the headers of a stranger:

1. check the work of each one, and that each follows the one before;
2. add up their work, and compare it with the least of the network: `U256::from(work) >= ChainParameters::MAINNET.minimum_chain_work()`;
3. until it is reached, keep as little as you can. `permitted_difficulty_transition` lets you drop a chain whose difficulty is absurd, and `headers_sync` gives the numbers nodes use to go through a long chain twice without storing it the first time.

## What you must watch

- **The link to the parent** is yours to check: see [Check a header](check-a-header.md).
- **Your clock.** If it is wrong by hours, you will refuse good blocks.
- **`time-too-new`** is not for ever. Never remember such a header as invalid.
- **A context error** is not a verdict: your own chain has a hole. Do not punish the peer for it.

## Report a fault

A header that this crate judges otherwise than the network does is a vulnerability. Do not open an issue: use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/consensus).
