<!-- title: How the Bitcoin 2050 crates fit together -->
<!-- description: Which Bitcoin 2050 crate needs which, which ones stand alone, and what passes from one to the next, from raw bytes to a validated chain. -->
# How they fit together

You never need all of them. More than half of the Rust crates use no other crate of this guide, or only [`primitives`](primitives/README.md), and Cargo brings what the others need.

## Those that stand alone

`primitives`, [`mempool-cluster`](mempool-cluster/README.md), [`partial-archives`](partial-archives/README.md), [`ipc`](ipc/README.md), [`zmtp`](zmtp/README.md), [`timed-stream`](timed-stream/README.md), [`zstd`](zstd/README.md) and [`obfuscation`](obfuscation/README.md) use no other crate of this guide. So do the signature libraries.

## Those built on others

| Crate | Uses |
| --- | --- |
| [`consensus`](consensus/README.md) | `primitives` |
| [`compact-encoding`](compact-encoding/README.md) | `primitives` |
| [`miniscript`](miniscript/README.md) | `primitives`, unless you turn the descriptors off |
| [`p2p`](p2p/README.md) | `primitives`, [`timed-stream`](timed-stream/README.md) |
| [`private-line`](private-line/README.md) | `primitives`, [`shrincs-rs`](shrincs-rs/README.md), `timed-stream` |
| [`script`](script/README.md) | `primitives`, `consensus` |
| [`block-files`](block-files/README.md) | `primitives`, `compact-encoding`, `obfuscation` |
| [`block-codec`](block-codec/README.md) | `primitives`, `compact-encoding`, `zstd` |
| [`utxo-store`](utxo-store/README.md) | `primitives`, `compact-encoding`, `obfuscation` |
| [`snapshot`](snapshot/README.md) | `primitives`, `consensus`, `compact-encoding`, `utxo-store` |
| [`swiftsync`](swiftsync/README.md) | `primitives`, `consensus`, `compact-encoding`, `utxo-store` |
| [`validation`](validation/README.md) | `primitives`, `consensus`, `script`, `utxo-store`, `block-files` |
| [`block-template`](block-template/README.md) | `primitives`, `consensus`, `script`, `utxo-store`, `validation`, `mempool-cluster` |

## The way of a block

A block goes through them in this order, whether it comes from a peer or from a disk:

1. **Bytes.** `p2p` receives them from a peer, or `block-files` finds them in the files of a node.
2. **A block.** `primitives` turns the bytes into a header and transactions, and computes the hashes.
3. **Its place.** `consensus` checks the header: the work, the difficulty, the time, the version. Then what depends on the height: the lock times, and the height written in the coinbase.
4. **Its transactions.** `validation` checks the block and finds the coin that each input spends. `script` says whether the input may spend it.
5. **The coins it leaves.** `utxo-store` removes the coins spent and adds the new ones.

`validation` can do all of it from the files of a node, with one call. When you bring the blocks yourself, it leaves you step 3, but for the work. Take the others one by one when you need only one step, or when you want to do the rest yourself.

## The same types everywhere

The crates share the types of `primitives`: a `Transaction` decoded by one is the `Transaction` that the next one takes. Those built on `consensus` share its `Network` too.

`private-line` has the `PublicKey` and the `SecretKey` of the crate of SHRINCS, and gives them under its own name too.

Two names exist twice, and are not the same type. `utxo-store` has an `OutPoint` of its own, whose txid is 32 plain bytes: `into()` goes from one to the other. `p2p`, which does not need the rules, has a `Network` of its own.

Amounts are in satoshis. When a number has a unit, its name says so: `amount_sats`, `size_bytes`.
