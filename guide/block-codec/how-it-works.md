<!-- title: What makes a Bitcoin block compressible, and what does not -->
<!-- description: Shapes and sixteen streams of a stored Bitcoin block, the templates and frames that are removed, the format, and what a damaged or hostile record can do. -->
# How it works

## What is removed

- **The scripts of the outputs.** Nearly all of them follow one of nine templates. A code replaces the template, and only the hash or the key is kept: see [`compact-encoding`](../compact-encoding/README.md).
- **The frame of the signatures.** Around the two numbers of an ECDSA signature there are bytes that follow from their size.
- **The txids of the block itself.** An input that spends a transaction of the same block names it by its position, and its txid is computed again when the block is read. Those that would take the longest are written, for two hundredths of the size at most.
- **The lengths** that follow from something else.

Anything unusual is kept as it is. A block always comes back exactly, whatever is in it.

## The shapes

Take away what differs from one transaction to the next, and what is left is its shape: how many inputs and outputs, and what kind each of them is. A block of 3,000 transactions has far fewer shapes. One that several transactions share is written once, and each of them names it with one byte.

Reading a block back is then a loop with few questions: the shape says what comes next, and nearly all of it has a fixed size.

## What is sorted

What differs goes into sixteen streams, one for each kind: txids, hashes, keys, signatures, amounts, and so on. A value that comes again is a distance back to the first one.

Hashes, keys and signatures look like random bytes, and nothing makes them smaller. They are the larger part of a recent block, so they are stored as they are, and copied back at once. Only the other streams go to zstd, in two frames: the codes, then the scripts and data that follow no template.

## The record

| Bytes | What they are |
| ---: | --- |
| 1 | the version of the record, 2 |
| 1 | how it is compressed |
| 1 to 4 each | the size of each of the sixteen streams |
| that many | the streams |
| 8 | a checksum of all the bytes before it, XXH3 |

Sixteen sizes are too much for a tiny block, such as the first ones of the chain. Below 4,096 bytes, unless you asked for `Serialized`, the block is stored in the smallest of three forms: this one, the block as it is, or the packed form of [`encode_block`](your-own-compressor.md), which has eight streams. The two others are in a record of version 1, and so is a larger block that is kept as it is:

| Bytes | What they are |
| ---: | --- |
| 1 | the version of the record, 1 |
| 1 | packed, or as it is |
| 1 | how it is compressed |
| 1 to 4 each | the size before and after |
| that many | the content, compressed or not |
| 8 | a checksum of the first bytes and of the content before it was compressed, XXH64 |

The packed form has a version too, `PACKED_FORMAT_VERSION`. A version of the crate that changes a format changes its number, so that an old record is not read in the wrong way.

## Safety

- **A record damaged by accident** gives an error, and not another block: the checksum covers all of it.
- **A hostile record** cannot take your memory. Every size is compared with the largest block, 4,000,000 bytes, before anything is reserved, and a block stops growing there.
- **The checksum is not a signature.** It finds an accident, not a person who changes a record and its checksum. If records come from strangers, compare the hash of the block with the one you expect.

If bytes make the crate panic, hang or give a wrong block, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/block-codec), not an issue.

## How it is checked

- Blocks of mainnet of several years, and drawn ones: packed, read back, compared byte for byte.
- The formats, frozen: records made by the first version still read.
- Every byte of a record changed, one after the other.
- Fuzz targets for the packing and for the reading.
