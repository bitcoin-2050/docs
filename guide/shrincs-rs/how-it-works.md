<!-- title: Inside the SHRINCS Rust crate: lanes, engines and test vectors -->
<!-- description: How the crate bitcoin2050-shrincs computes hash-based signatures in Rust, its four SHA-256 engines, and how it is tested against the reference of BIP 363. -->
# How it works

Why hashes, what a key that signs once is, and why there are two trees: see the page [How it works](../shrincs/how-it-works.md) of the version in C. The scheme is the same, to the byte.

## The code

A signature opens dozens of chains of hashes that do not depend on each other. The crate walks them side by side, and hands the hashes to an engine by groups. There are four engines, and all give the same result:

- the portable one, in plain Rust;
- the SHA-2 instructions of 64-bit ARM processors, with the feature `arm-sha2`;
- the SHA instructions of x86-64 processors, with the feature `x86-sha-ni`;
- AVX2 on x86-64 processors that lack them, eight hashes at once, with the feature `x86-avx2`, which brings the third one too.

`verify`, `generate_keys`, `sign_stateless` and `sign_stateful` take the fastest one of your build that the processor has. The functions whose names end with `_with_engine` let you choose.

`verify` also tells what the signature was, and how many times SHA-256 ran. The BIP gives the number that this should be, and the tests compare the two.

## How it is tested

- The signatures made by the reference program of the BIP are accepted, and those that it signs are made again byte for byte, with each engine.
- Faults are put in the code on purpose, one at a time, and the tests must see each of them.
- A signer that keeps its state on the disk is killed before the new state replaces the old one, just after, and once it has signed, again and again. No leaf signs twice.
- The [version in C](../shrincs/README.md) gives the same bytes.
- The verification of a signature has a [proof](proofs.md), down to SHA-256.

All of this was done by the project itself, on a 64-bit ARM processor and on an x86-64 one.
