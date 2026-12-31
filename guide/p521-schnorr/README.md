<!-- title: P-521 Schnorr signatures in C: bitcoin2050-p521-schnorr -->
<!-- description: bitcoin2050-p521-schnorr makes and checks Schnorr signatures on the curve P-521 in C99: one source file to compile, no allocation. It is not post-quantum. -->
# p521-schnorr, in C

`bitcoin2050-p521-schnorr` makes and checks Schnorr signatures on the curve P-521, in C: keys of 66 bytes, signatures of 131. One source file to compile, no dependency, no memory allocation. It follows draft 6 of [libp521](https://github.com/Roasbeef/libp521), a proposal for Bitcoin.

**This is not post-quantum.** P-521 is an elliptic curve: a large quantum computer breaks it, as it breaks the curve that Bitcoin uses today. It only has a wider margin against ordinary computers. For signatures that a quantum computer is not known to break, see [`shrincs`](../shrincs/README.md).

**The draft can still change: a later version can refuse the signatures made today.**

It is for those who study the proposal, compare it, or prepare for it. The same library exists [in Rust](../p521-schnorr-rs/README.md): what one signs, the other accepts.

## Install

```sh
git clone https://github.com/bitcoin-2050/p521-schnorr
cc -std=c99 -O2 -Ip521-schnorr/include -c p521-schnorr/src/p521_schnorr.c
```

[Add it to your project](build.md) has the other ways: CMake, an installed library, and the modules, which are off unless you ask for them.

## What you can do

| Page | For |
| --- | --- |
| [Sign and verify](sign.md) | a key, a signature, its check |
| [Verify many signatures at once](many.md) | faster from 64 on |
| [Sign together](joint.md) | one signature made by several keys |
| [Let some of you sign](threshold.md) | two of three, or five of nine |
| [Lock a signature to a secret](adaptor.md) | two payments together, or none |
| [Put data in a key](commitments.md) | a key that commits to a contract, a tree, anything |
| [Make a tree of keys](key-tree.md) | all your keys from one seed |

## Limits

- It draws no random byte: you give them.
- It reads no transaction. Bitcoin has no rule for these signatures today: it is a proposal.

## The rest

- [Keep the secret key safe](safety.md): randomness, copies, time.
- [Proofs](proofs.md), function by function, and their assumptions.
- [How it works](how-it-works.md): the format, the draft, the tests.
- [Errors](errors.md): every reason of a refusal.
- The code is on [GitHub](https://github.com/bitcoin-2050/p521-schnorr), under the MIT licence. Its header says everything about each function.
