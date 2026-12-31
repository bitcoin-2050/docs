<!-- title: Licenses of the Bitcoin 2050 libraries: Apache, AGPL and MIT -->
<!-- description: Which Bitcoin 2050 library is under Apache-2.0, AGPL-3.0 or MIT, what each license asks of a program that uses it, and what applies to the examples here. -->
# Licenses

Each library has its own. Look before you choose: they do not ask the same of you.

| Library | License |
| --- | --- |
| [`block-codec`](block-codec/README.md) | Apache-2.0 |
| [`block-files`](block-files/README.md) | Apache-2.0 |
| [`block-template`](block-template/README.md) | AGPL-3.0-or-later |
| [`compact-encoding`](compact-encoding/README.md) | Apache-2.0 |
| [`consensus`](consensus/README.md) | AGPL-3.0-or-later |
| [`ipc`](ipc/README.md) | Apache-2.0 |
| [`mempool-cluster`](mempool-cluster/README.md) | Apache-2.0 |
| [`miniscript`](miniscript/README.md) | Apache-2.0 |
| [`obfuscation`](obfuscation/README.md) | Apache-2.0 |
| [`p2p`](p2p/README.md) | Apache-2.0 |
| [`p521-schnorr`](p521-schnorr/README.md), in C | MIT |
| [`p521-schnorr-rs`](p521-schnorr-rs/README.md), in Rust | MIT |
| [`partial-archives`](partial-archives/README.md) | Apache-2.0 |
| [`primitives`](primitives/README.md) | Apache-2.0 |
| [`private-line`](private-line/README.md) | Apache-2.0 |
| [`script`](script/README.md) | AGPL-3.0-or-later |
| [`shrincs`](shrincs/README.md), in C | MIT |
| [`shrincs-rs`](shrincs-rs/README.md), in Rust | MIT |
| [`snapshot`](snapshot/README.md) | AGPL-3.0-or-later |
| [`swiftsync`](swiftsync/README.md) | AGPL-3.0-or-later |
| [`timed-stream`](timed-stream/README.md) | Apache-2.0 |
| [`utxo-store`](utxo-store/README.md) | AGPL-3.0-or-later |
| [`validation`](validation/README.md) | AGPL-3.0-or-later |
| [`zmtp`](zmtp/README.md) | Apache-2.0 |
| [`zstd`](zstd/README.md) | Apache-2.0 |

[The node](node/README.md), which is made of them, is under the AGPL-3.0 or later.

## What each one asks

- **MIT**: keep the `LICENSE` file with the code.
- **Apache-2.0**: keep the `LICENSE` and `NOTICE` files with the code, and say what you changed in its files.
- **AGPL-3.0 or later**: if you give others a program built with the code, or let them use it over a network, you owe them the source of the whole program, under the same license.

[`private-line`](private-line/README.md) brings two libraries under the BSD 3-clause license, `curve25519-dalek` and `subtle`: a program that you give away keeps their notices too.

This is a summary. The text of the license decides, and it is in each repository.

## The examples

The text and the examples of this guide are under Apache-2.0. **A program that uses a library under the AGPL must respect the AGPL, even if the example that you copied is under Apache-2.0.**

The libraries under Apache-2.0 and MIT use none of those under the AGPL. You can take them alone.

## The author

Everything here is copyright 2026 Mounir R'Quiba, but for the works that a `NOTICE` file names. The [compression of zstd](zstd/README.md), for instance, follows the design of a library whose authors have their own notice.
