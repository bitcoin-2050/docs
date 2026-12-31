<!-- title: Which Bitcoin library for Rust or C do you need? -->
<!-- description: A table from what you want to do with Bitcoin data to the library that does it: blocks, scripts, coins, snapshots, peers, mining, signatures. -->
# Which one to take

You want your own node, a wallet, or to mine? Take [the node](node/README.md). The rest of this page is for those who write programs.

Find what you want to do. The name on the right is the library that does it.

## Read and check

| I want to… | Take |
| --- | --- |
| read a block or a transaction, compute a txid, read or write an address | [`primitives`](primitives/README.md) |
| check a block header, know the next difficulty or the subsidy of a block | [`consensus`](consensus/README.md) |
| know if an input may spend a coin, or what a wallet must sign | [`script`](script/README.md) |
| write, check or read a script with several keys, delays or secrets | [`miniscript`](miniscript/README.md) |
| validate whole blocks, or a whole chain | [`validation`](validation/README.md) |

## Keep the coins

| I want to… | Take |
| --- | --- |
| keep the unspent coins on disk, and follow the chain | [`utxo-store`](utxo-store/README.md) |
| read, check or write the snapshot of a node | [`snapshot`](snapshot/README.md) |
| check the history in any order, on many threads | [`swiftsync`](swiftsync/README.md) |

## Keep the blocks

| I want to… | Take |
| --- | --- |
| go through the block files of a node | [`block-files`](block-files/README.md) |
| store a block in fewer bytes | [`block-codec`](block-codec/README.md) |
| write numbers, amounts and scripts in few bytes, in a format of my own | [`compact-encoding`](compact-encoding/README.md) |
| mask files as nodes do, or remove the mask | [`obfuscation`](obfuscation/README.md) |
| keep a part of the old blocks, and know who has the others | [`partial-archives`](partial-archives/README.md) |
| compress and decompress with zstd, without a C library | [`zstd`](zstd/README.md) |

## Talk to nodes, and mine

| I want to… | Take |
| --- | --- |
| connect to a node as a peer, get headers and blocks | [`p2p`](p2p/README.md) |
| choose the transactions that pay the most in a group | [`mempool-cluster`](mempool-cluster/README.md) |
| build a block to mine | [`block-template`](block-template/README.md) |
| get work from a node through its Unix socket | [`ipc`](ipc/README.md) |
| hear about new blocks through ZeroMQ, or publish messages | [`zmtp`](zmtp/README.md) |

## Join two programs of your own

| I want to… | Take |
| --- | --- |
| have two programs of mine talk over any network, and nobody else read it or come in | [`private-line`](private-line/README.md) |
| wait for an answer over TCP, do something else, and wait again without losing a byte | [`timed-stream`](timed-stream/README.md) |

They have nothing to do with Bitcoin. For a site that anybody visits, take HTTPS.

## Sign with something else than today's curve

| I want to… | Take |
| --- | --- |
| try SHRINCS, signatures made of hashes, against quantum computers | `shrincs`, [in C](shrincs/README.md) or [in Rust](shrincs-rs/README.md) |
| try Schnorr signatures on the curve P-521 | `p521-schnorr`, [in C](p521-schnorr/README.md) or [in Rust](p521-schnorr-rs/README.md) |

These two are experimental. They follow drafts that can still change: a later version can refuse the signatures made today. P-521 is an elliptic curve, which a large quantum computer breaks: it is not post-quantum.
