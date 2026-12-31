<!-- title: Post-quantum signatures for Bitcoin in C: SHRINCS, BIP 363 -->
<!-- description: bitcoin2050-shrincs makes and checks SHRINCS signatures in C99, with nothing but SHA-256 inside: short ones that need a state, and larger ones that do not. -->
# shrincs, in C

`bitcoin2050-shrincs` makes and checks signatures that a quantum computer is not known to break. This is SHRINCS, the scheme of [BIP 363](https://github.com/SHRINCS/shrincs-bip), a proposal for Bitcoin, in C. There is nothing but SHA-256 inside. One source file to compile, no dependency, no memory allocation.

**It is experimental.** BIP 363 is a draft, version 0.2.0: a later version can refuse the keys and the signatures made today. No standard describes this scheme yet.

It is for those who study the proposal, compare it, or prepare for it. The same library exists [in Rust](../shrincs-rs/README.md): keys, signatures and states are the same bytes.

## Two ways to sign, with one key

| | Size | What it needs |
| --- | ---: | --- |
| [Without a state](sign.md) | 5,777 bytes | nothing |
| [With a state](stateful.md) | 548 bytes for the first, 4,615 at most | a counter that never goes back, stored before each signature |

The short ones have one rule: **if the counter ever goes back, anyone can forge your signature.** When you are not sure of it, sign without a state.

## Install

```sh
git clone https://github.com/bitcoin-2050/shrincs
cc -std=c99 -O2 -Ishrincs/include -c shrincs/src/shrincs.c
```

[Add it to your project](build.md) has the other ways: CMake, an installed library.

## What you can do

| Page | For |
| --- | --- |
| [Sign and verify](sign.md) | a key, a signature without a state, its check |
| [Sign with a state](stateful.md) | short signatures, and how never to use a leaf twice |
| [Choose the shape of the key](shape.md) | how many short signatures, and of which size |

## Limits

- It draws no random byte: you give 48 of them for a key.
- It writes no file. Storing the state is yours, and it is the hard part.
- It reads no transaction. Bitcoin has no rule for these signatures today: it is a proposal.

## The rest

- [Keep the key and its state safe](safety.md): what can go wrong, from the most dangerous.
- [Proofs](proofs.md), function by function, and their assumptions.
- [How it works](how-it-works.md): hashes, trees, and what it is compared with.
- [Errors](errors.md): every reason of a refusal.
- The code is on [GitHub](https://github.com/bitcoin-2050/shrincs), under the MIT licence. Its header says everything about each function.
