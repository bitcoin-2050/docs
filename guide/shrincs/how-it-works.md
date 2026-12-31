<!-- title: How SHRINCS signatures work: hash chains, trees and a counter -->
<!-- description: Why hash-based signatures resist a quantum computer, what a one-time key is, how SHRINCS joins a small stateful tree with a large stateless one, and its tests. -->
# How it works

## Why hashes

The signatures of Bitcoin today rest on elliptic curves, which a large quantum computer would break. SHRINCS rests on SHA-256 alone: to forge, one must find an input that gives a known hash. No method is known that makes this easy, even with a quantum computer.

## A key that signs once

Take a secret number and hash it fifteen times. The last hash is public. To sign the digit 9, give the hash number 9: anybody can hash it six more times and find the public one, and nobody can go back. A signature opens 32 such chains, one for each digit of the message's hash.

Two signatures with the same chains reveal two places in each, and all those between. **This is why such a key signs once.**

## Two trees

One public key must stand for many of these keys. They are the leaves of a tree of hashes, and its root is public. A signature shows the path from its leaf to the root.

A SHRINCS key has two:

- **A small tree, with a state.** Its leaves are used in order. The path is short, and so is the signature. Something must remember which leaf comes next.
- **A huge tree, without a state.** The leaf is taken from the hash of the message, among 2^45 of them. Two messages rarely meet on one, and a leaf can sign a few of them. The signature is longer. It is built like SLH-DSA, the standard [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final), with parameters of its own.

The public key is 48 bytes: a public seed, and the two roots. A verifier needs to know neither which way was used nor how many times.

## What is not a standard

SHRINCS itself is a draft for Bitcoin, BIP 363, at version 0.2.0. It can change, and then old signatures are refused by a new version.

## How it is tested

- The signatures made by the reference program of the BIP are accepted, and those that it signs are made again byte for byte.
- Valid and damaged signatures are judged by this library and by that program: they agree.
- Faults are put in the code on purpose, one at a time, and the tests must see each of them.
- The [version in Rust](../shrincs-rs/README.md) gives the same bytes.
- The tests pass with Clang and with GCC, and under the detectors of bad addresses and of undefined behaviour.
- A fuzzing program has run for a short time only on this version.
- The verification of a signature has a [proof](proofs.md), down to SHA-256.

All of this was done by the project itself, on 64-bit ARM processors, and the tests on x86-64 too.
