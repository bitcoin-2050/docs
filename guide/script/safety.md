<!-- title: Run Bitcoin scripts from strangers safely in Rust -->
<!-- description: What a hostile Bitcoin script cannot do to bitcoin2050-script: no panic, no memory above the limits. And what is left to you: the coins, the time, the rules. -->
# Scripts from strangers

Anyone can write a script and send it to you. The crate is made for that: the transaction, the scripts and the witness are all treated as written by someone who wants your program to stop.

## What a script cannot do

- **Make the crate panic.** A script that is cut, empty, or made of random bytes gets a verdict, as any other.
- **Take more memory than the rules allow.** The size of a push is checked against the bytes that are really there before it is read, and the two stacks hold 1,000 elements together, of 520 bytes at most.
- **Make you hash the same transaction for each of its segwit or taproot inputs.** What these inputs have in common is hashed once: see [How it works](how-it-works.md). An input from before segwit is another matter, below.
- **Change a verdict with the time or the order.** There is no clock, no randomness, and no global state but tables that are made once.

## What you must watch

- **The coins you give.** The crate believes the amounts and the scripts of the spent outputs. Take them from your own set of coins, never from the person who sends you the transaction.
- **The time of large transactions.** A valid transaction can hold thousands of signatures, and each input from before segwit hashes the whole transaction again: a thousand of them hash it a thousand times. The rules put a bound on it, but it can still take a while: [count the signatures](count-signatures.md) first, and judge outside of a thread that must answer quickly.
- **The rules you ask for.** With `VerificationFlags::NONE`, a segwit output can be spent by anybody. Use the rules of a block unless you study a script.

## Secrets

There are none here. The crate verifies signatures and computes the hashes to sign: no private key ever enters it.

## Report a fault

A script that makes the crate panic, hang, or answer otherwise than the network is a vulnerability. Do not open an issue: use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/script).
