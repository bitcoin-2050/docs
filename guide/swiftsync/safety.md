<!-- title: Is SwiftSync safe? What must be trusted, and what must not -->
<!-- description: In SwiftSync neither the hints nor the coins given by peers are trusted: what each lie does, why the salt must stay secret, and what is left to check. -->
# Lies, and the salt

## Nobody has to be trusted

- **A false hint** makes the two sums different. It costs you the time of the check, not a wrong answer.
- **A false coin** does the same.
- **A malformed file or message** is refused when it is read, with its place, before anything is allocated from a size it announces. One that was only changed may still read: the sums find it.

So take the hints and the coins from whoever has them. The worst they can do is to make you start again in the usual way.

## The salt

`Salt::from_operating_system` draws it. It is the one thing that must stay secret until the end:

- draw a new one for each validation;
- never write it to a file or to a log;
- if the system gives no randomness, do not start. The error says so.

The feature `insecure-fixed-secrets` allows a fixed salt, for tests that must give the same result twice. Never turn it on in a program: with a salt that is known, anyone can make a false set of coins that passes.

Comparing the same table on two machines of yours is another use: both need the same secret. Draw it once, give it to the other machine with `SharedSecret::as_bytes` and `SharedSecret::from_bytes`, and send the sums with `Aggregate::to_bytes`. Whoever reads that secret, and can write in one of the tables, can make it wrong with the same sum: keep it like a key, and never use it for a validation.

Such a secret validates no chain. `ListHasher::new` takes it to compare lists, and `apply_hints` takes a `CoinHasher` alone, whose `Salt` is drawn by the system and never leaves the program.

## What you must still check

The sums say that each coin given was made by the chain, and spent once. They say nothing of the rest: a transaction that gives more than it takes, a wrong signature, a coinbase spent too early, a header without work. Check these on each block with the coins of `HintedOutcome::spent`, as you would with coins found in a set.

## The final set

It is proved only once both last checks passed. Keep it aside until then: a program that uses it earlier trusts the hints.

## Report a fault

A lie that passes is a vulnerability. Do not open an issue: use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/swiftsync).
