<!-- title: Is it safe to use a Bitcoin UTXO snapshot from someone else? -->
<!-- description: What a false or damaged Bitcoin UTXO snapshot can do, why its hash must come from elsewhere, and what bitcoin2050-snapshot refuses before that. -->
# Files from strangers

A snapshot is large, so people download it, from anyone. That is fine, as long as its hash does not come from the same place.

## What a false snapshot does

It invents coins, or leaves some out. A program that believes it will accept payments made of nothing, or refuse good ones, and follow a chain of its own. Nothing in the file shows it: only the hash does. So check first, use after.

## What a hostile file cannot do

- **Take your memory.** No size read from the file is reserved. The count it announces bounds a loop, nothing else.
- **Fill your disk.** `verify_snapshot` writes nothing.
- **Stop your program.** Damaged bytes give an error, with the place of the fault, and not a panic.
- **Pass an absurd amount.** An amount above 21 million coins is refused where it is read, even one that would become small again once its first bits are lost. Nodes do not write one, and this crate is stricter than they are on that point.

## What you must watch

- **The file can change** between the check and the load. Hash the coins again while you load them.
- **The anchor.** `from_trusted_values` says what it means: a wrong hash there makes a false file true.
- **The count of coins** in the metadata comes from the file. It is known to be right only once the file was read to the end.

## Report a fault

A false file that passes the check, or a file that makes the crate panic, is a vulnerability. Do not open an issue: use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/snapshot).
