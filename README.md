# Bitcoin 2050 documentation

[![tests](https://github.com/bitcoin-2050/docs/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/bitcoin-2050/docs/actions/workflows/tests.yml) [![license](https://img.shields.io/badge/license-Apache--2.0-blue)](https://github.com/bitcoin-2050/docs/blob/main/LICENSE)

![The guide to Bitcoin 2050: the node and its libraries in Rust and in C, one section for each, in plain Markdown.](https://bitcoin2050.org/pictures/docs/cover.svg)

The guide to Bitcoin 2050: the node, and its libraries in Rust and in C, one section for each. Read it [here](guide/README.md): the pages are plain Markdown, and [SUMMARY.md](guide/SUMMARY.md) lists them in order.

## Build the site

You need Rust, [mdBook](https://rust-lang.github.io/mdBook/) 0.5.4 and Python 3 for the preview:

```sh
cargo install mdbook --version 0.5.4 --locked
./build.sh
./preview.sh
```

The site is then at <http://localhost:4672>.

## Check it

```sh
./check.sh
```

It builds the site, follows every link, compiles every example and runs those that need no node. Then it builds the node, and plays the commands of its pages against it, on regtest and on `127.0.0.1` only. That takes a node of its own for each page, which it stops at the end.

The examples in Rust take the libraries from crates.io. The rest comes from directories beside this repository: the node, the libraries in C, and the sources that a page is compared with, for its features, its license or its limits. The examples in C are compiled with `clang`, or with the compiler that `EXAMPLES_CC` names. `NODE_PROGRAMS` names a directory where the node is already built. On macOS 26, take the one of LLVM (`brew install llvm`): `./check.sh` finds it.

```text
bitcoin2050/
  docs/                 this repository
  node/                 the node
  crates/
    block-codec/        one directory for each library in Rust
    block-files/
    ...
  c-libraries/
    p521-schnorr/       one for each library in C
  proofs/
    p521-schnorr-proofs/
```

To get them, from the directory that holds `docs`:

```sh
git clone https://github.com/bitcoin-2050/node
for name in block-codec block-files block-template compact-encoding consensus ipc \
  mempool-cluster miniscript obfuscation p2p p521-schnorr-rs partial-archives primitives private-line \
  script shrincs-rs snapshot swiftsync timed-stream utxo-store validation zmtp zstd
do
  git clone "https://github.com/bitcoin-2050/$name" "crates/$name"
done
for name in p521-schnorr shrincs
do
  git clone "https://github.com/bitcoin-2050/$name" "c-libraries/$name"
  git clone "https://github.com/bitcoin-2050/$name-proofs" "proofs/$name-proofs"
done
```

To read the pages, to build the site or to try an example in Rust, you need none of them.

## Where things are

- `guide/`: the pages.
- `theme/`: the look of the site, and its fonts and icons.
- `site-builder/`: what is done after mdBook. It gives each page its address, its description and its menu, colours the code, and refuses a broken link.
- `examples-check/`: every example of the guide, as a test.

## License

Copyright 2026 Mounir R'Quiba. Apache License 2.0: keep the LICENSE and NOTICE files if you reuse this text or this code. Each library has a license of its own.

To report a bug or send a change, read [CONTRIBUTING.md](CONTRIBUTING.md) first. Part of [Bitcoin 2050](https://bitcoin2050.org).
