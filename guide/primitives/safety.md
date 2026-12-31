<!-- title: Decode Bitcoin data from strangers safely in Rust -->
<!-- description: What a hostile block or transaction cannot do to bitcoin2050-primitives: no panic, no memory for a count without data, no trailing bytes. -->
# Bytes from strangers

A block comes from a peer you do not know. The decoder is written for that.

## What the bytes cannot do

- **Make it panic.** Every read checks what is left first. A fault is an error with its position.
- **Take memory for nothing.** A few bytes can announce millions of inputs. Memory is reserved for what the bytes received can really hold, never for what they announce.
- **Hide something at the end.** `decode_exact` refuses bytes after the value.
- **Say the same thing in two ways.** A longer form than needed is refused, so a txid hashed from the bytes is the right one.

## How much memory

A decoded block takes more room than its bytes. The worst case is a block made of the smallest transactions: 12 bytes of memory for each byte received, on a 64-bit machine. For a block of 4 MB, this is under 50 MB. The number of witness items changes nothing: a witness is kept as it was received.

You choose the size you accept before you decode. No valid block is larger than 4,000,000 bytes.

## What you must watch

- **A decoded block is not a valid block.** Amounts, scripts and signatures are as the stranger wrote them.
- **An amount can be negative**, or above 21 million bitcoins. Check it before you add it to anything.
- **`is_mutated`**: see [Hashes and Merkle roots](hashes.md). Without it, a stranger can make you refuse a good block for ever.

## Report a fault

Bytes that make the crate panic, hang or take more memory than this are a vulnerability. Do not open an issue: use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/primitives).
