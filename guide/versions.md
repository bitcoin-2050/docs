<!-- title: Versions of the Bitcoin 2050 libraries, and what may change -->
<!-- description: How the Bitcoin 2050 libraries are numbered, which update is safe to take, what a draft changes for the signature libraries, and which version gets fixes. -->
# Versions

Today the node and every library are at version 1.0.0. `bitcoin2050d --version` says which node you have.

Each library then has a version of its own, with three numbers:

| What changes | It means |
| --- | --- |
| the last, 1.0.1 | a fault is fixed: take it |
| the second, 1.1.0 | something is new, and your program still compiles |
| the first, 2.0.0 | something that you use may have changed: read what before you update |

`cargo update` never takes a new first number by itself. In a program, keep `Cargo.lock` in your repository: everybody then builds the same thing.

Libraries that work together exchange types. If `cargo` says that it expected a type and found the same one, two versions of a library are in your program: `cargo tree -d` names them.

## Signatures follow a draft

[`p521-schnorr`](p521-schnorr/README.md) and [`shrincs`](shrincs/README.md) follow texts that can still change. When a text changes a key or a signature, **what the old version signed is refused by the new one**, and the first number changes. Keep the number of the draft with what you store.

The keys of [`private-line`](private-line/README.md) are those of SHRINCS: when they change, both ends of a call must take the new version, and make new keys.

## The guide

It describes the last version of each library. For an older one, read the documentation that comes with it, on [docs.rs](https://docs.rs) for the crates, and in its repository.

## Fixes

Faults are fixed in the last version only.
