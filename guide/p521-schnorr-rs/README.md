<!-- title: Schnorr signatures on P-521 in Rust, without unsafe code -->
<!-- description: The Rust crate bitcoin2050-p521-schnorr makes and checks Schnorr signatures on the curve P-521: no dependency, no unsafe code, no_std. It is not post-quantum. -->
# p521-schnorr, in Rust

The crate `bitcoin2050-p521-schnorr` makes and checks Schnorr signatures on the curve P-521: keys of 66 bytes, signatures of 131. No dependency, no `unsafe` code, no operating system needed. It follows draft 6 of [libp521](https://github.com/Roasbeef/libp521), a proposal for Bitcoin.

**This is not post-quantum.** P-521 is an elliptic curve: a large quantum computer breaks it, as it breaks the curve that Bitcoin uses today. It only has a wider margin against ordinary computers. For signatures that a quantum computer is not known to break, see [`shrincs`](../shrincs-rs/README.md).

**The draft can still change: a later version can refuse the signatures made today.**

It is for those who study the proposal, compare it, or prepare for it. The same library exists [in C](../p521-schnorr/README.md): what one signs, the other accepts.

## Install

```sh
cargo add bitcoin2050-p521-schnorr
```

You need Rust 1.89 or later. The feature `alloc`, on by default, is for the verification of many signatures, and keeps a secret key on the heap, where a key that moves leaves nothing behind. Without it, the crate needs no memory allocation and no standard library: read then [Keep the secret key safe](safety.md).

## What you can do

| Page | For | Feature |
| --- | --- | --- |
| [Sign and verify](sign.md) | a key, a signature, its check | |
| [Verify many signatures at once](many.md) | faster from 64 on | `alloc`, on by default |
| [Sign together](joint.md) | one signature made by several keys | `musig2` |
| [Let some of you sign](threshold.md) | two of three, or five of nine | `frost` |
| [Lock a signature to a secret](adaptor.md) | two payments together, or none | `adaptor` |
| [Put data in a key](commitments.md) | a key that commits to a contract, a tree, anything | `tweak` |
| [Make a tree of keys](key-tree.md) | all your keys from one seed | `derivation` |

## Limits

- It draws no random byte: you give them.
- It reads no transaction. Bitcoin has no rule for these signatures today: it is a proposal.

## The rest

- [Keep the secret key safe](safety.md): randomness, copies, time.
- [Proofs](proofs.md), function by function, and their assumptions.
- [How it works](how-it-works.md): the code, and what it is compared with.
- [Errors](errors.md): every reason of a refusal.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-p521-schnorr).
- The code is on [GitHub](https://github.com/bitcoin-2050/p521-schnorr-rs), under the MIT licence.
