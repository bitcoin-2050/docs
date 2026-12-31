<!-- title: Bitcoin libraries in Rust and C: the Bitcoin 2050 documentation -->
<!-- description: Guide to the libraries of Bitcoin 2050: read blocks, check rules and signatures, keep coins, talk to nodes, prepare blocks. In Rust and in C. -->
# Bitcoin 2050 documentation

Bitcoin 2050 is [a Bitcoin node](node/README.md) written in Rust. Many of its parts are useful without the node: to read a block, to check a signature, to keep a set of coins on disk. Each of them is a library of its own, with its own repository, and this guide explains the node and the libraries.

There are Rust crates for the data, the rules, the storage and the network of Bitcoin, some that serve far from it, for compression, messages or an encrypted call between two programs of your own, and two signature schemes, each in C and in Rust.

## Where to start

- [Build the node and run it](node/run-it.md): you want your own node, a wallet, or to mine.
- [Which one to take](which-one.md): you know what you want to do, and look for the library.
- [How they fit together](together.md): which one needs which, and what passes between them.
- [A first program](first-program.md): a short program that checks the first payment ever made with Bitcoin.

## How a section is made

The section about the node goes from the first start to what is missing. Every library has a section, always in the same order:

1. what it is for, how to install it, and what it does not do;
2. a page for each thing you may want to do, with an example you can copy;
3. how it works: the formats, and what is guaranteed;
4. what to know when the data comes from strangers, or when there are secrets to keep;
5. its errors, and what to do about each.

A page whose example reads a file, `block.raw` for instance, takes it from [`examples-check`](https://github.com/bitcoin-2050/docs/tree/main/examples-check), where the examples are compiled.

Every example here is a whole program or a whole function. They are all compiled, and run whenever they can be, before a page is published. The commands of the node are played too, against a real one.

## What to expect

- The Rust crates need Rust 1.89 or later. The node needs Rust 1.100.
- No library here connects to anything, or writes a file, unless you ask it to. Most of them take bytes and give an answer.
- Data that comes from outside is never trusted. A bad block, a bad file or a bad message gives an error that says what is wrong, not a panic.
- The licenses differ: Apache-2.0 or MIT for some, AGPL-3.0 or later for others. Look before you choose.

Part of [Bitcoin 2050](https://bitcoin2050.org).
