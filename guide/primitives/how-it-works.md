<!-- title: How a Bitcoin block decoder works: bitcoin2050-primitives -->
<!-- description: How bitcoin2050-primitives decodes Bitcoin blocks and transactions: what it accepts, one decoder for two forms, SHA-256 in hardware, and its proofs. -->
# How it works

## What is accepted

The decoder accepts what nodes accept when a peer sends them a block or a transaction, and refuses the rest. The old format and that of segwit (BIP144) are read by the same call, which tells them apart from the bytes.

Every encoding must be the shortest one. So the bytes received are the only encoding of what they hold: a transaction that decodes gives the same bytes back, and its txid can be hashed from the bytes as they came.

In three places, `rust-bitcoin` 0.32 and the network disagree on what decodes. This crate follows the network:

- a transaction without inputs, whose flags byte is zero, decodes;
- a transaction with the mark of segwit and no input is refused;
- a length is refused above 32 MiB, for witnesses as for the rest.

No valid block is concerned: other rules refuse such transactions anyway.

## One decoder, two forms

`Block` and `BlockView` are built by the same decoder. The first copies the scripts, the second borrows them. They cannot disagree on what is accepted.

## The scripts of the outputs

An output holds its script as `ScriptBytes`. The scripts of the usual addresses take 22 to 34 bytes: up to 38, they are kept in the output itself, and ask the allocator for nothing. A longer one has memory of its own.

It reads as a slice of bytes. To make one, call `.into()` on a vector, an array or a slice:

```rust
use bitcoin2050_primitives::ScriptBytes;

let script: ScriptBytes = [0x51, 0x20].into();
assert_eq!(script.len(), 2);
assert_eq!(script[0], 0x51);
```

## The formats

| What | Bytes |
| --- | --- |
| A header | 80: version, previous hash, Merkle root, time, bits, nonce |
| An input | 41 at least: txid, index, script, sequence |
| An output | 9 at least: amount, script |
| A transaction | version, inputs, outputs, witnesses if any, lock time |
| `CompactSize` | 1 up to 252, then a mark and 2, 4 or 8 bytes |

Numbers are little-endian. Hashes are stored in the order they are computed, and shown reversed.

## SHA-256

The hash uses the SHA-2 instructions of ARM and of x86 when the processor has them. On an x86 processor that has only the vectors of AVX2, many messages are hashed eight at a time, and a long one two blocks at a time. The choice is made when the program runs: the same program works on every processor. That takes the feature `std`, which is there by default; without it, only the instructions that you compile for are used. Three modules call these instructions, and hold the only `unsafe` code of the crate: the plain Rust version stays beside them as their reference.

## How it is checked

- **Real blocks**: decoded, encoded back to the same bytes, with the txids and the weight that `rust-bitcoin` computes.
- **The vectors of nodes**: the transactions that every node checks itself against.
- **Drawn transactions**, valid or damaged, with the verdict of the network and the hashes of another crate.
- **Fuzz targets** for blocks, transactions, addresses, and the SHA-256 of each kind of processor.
- **Proofs** with the Kani model checker: reading a number, a length or a slice never panics, never goes past the end, and never reserves more than the input can hold. They hold for any value and any position, not for some drawn ones.
