<!-- title: SHRINCS in Rust: post-quantum signatures of BIP 363 -->
<!-- description: The Rust crate bitcoin2050-shrincs makes keys, signs and verifies with SHRINCS, a proposal for Bitcoin that rests on SHA-256 alone. No dependency. Experimental. -->
# shrincs, in Rust

The crate `bitcoin2050-shrincs` makes and checks signatures that a quantum computer is not known to break. This is SHRINCS, the scheme of [BIP 363](https://github.com/SHRINCS/shrincs-bip), a proposal for Bitcoin. There is nothing but SHA-256 inside: no dependency, and no `unsafe` code unless you ask for it.

**It is experimental.** BIP 363 is a draft, version 0.2.0: a later version can refuse the keys and the signatures made today. No standard describes this scheme yet.

It is for those who study the proposal, compare it, or prepare for it. The same library exists [in C](../shrincs/README.md): keys, signatures and states are the same bytes.

## Two ways to sign, with one key

| | Size | What it needs |
| --- | ---: | --- |
| [Without a state](sign.md) | 5,777 bytes | nothing |
| [With a state](stateful.md) | 548 bytes for the first, 4,615 at most | a counter that never goes back, stored before each signature |

The short ones have one rule: **if the counter ever goes back, anyone can forge your signature.** When you are not sure of it, sign without a state.

## Install

```sh
cargo add bitcoin2050-shrincs
```

You need Rust 1.89 or later. The feature `arm-sha2` uses the SHA-2 instructions of 64-bit ARM processors. `x86-avx2` uses the SHA instructions of x86-64 ones, and AVX2 on those that lack them: a signature without a state then takes 0.14 s instead of 1.05 s. The program asks the processor when it runs, and does without where there is nothing: you can turn on both on any computer. They need the standard library: leave them out for a device without an operating system. They hold the only `unsafe` calls of the crate, two for each family of SHA instructions and one for AVX2, and they are off by default.

## What you can do

| Page | For |
| --- | --- |
| [Sign and verify](sign.md) | a key, a signature without a state, its check |
| [Sign with a state](stateful.md) | short signatures, and how never to use a leaf twice |

## Limits

- It draws no random byte: you give 48 of them for a key.
- It writes no file. Storing the state is yours, and it is the hard part.
- It reads no transaction. Bitcoin has no rule for these signatures today: it is a proposal.

## The rest

- [Keep the key and its state safe](safety.md): what can go wrong, from the most dangerous.
- [Proofs](proofs.md), function by function, and their assumptions.
- [How it works](how-it-works.md): the code, and what it is compared with.
- [Errors](errors.md): every reason of a refusal.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-shrincs).
- The code is on [GitHub](https://github.com/bitcoin-2050/shrincs-rs), under the MIT licence.
