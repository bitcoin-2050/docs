<!-- title: CompactSize, VARINT and LEB128 in Bitcoin: the differences -->
<!-- description: How LEB128, the node VARINT and CompactSize differ, how amounts are compressed by their zeros, and what a hostile input can do to bitcoin2050-compact-encoding. -->
# How it works

## Three ways to write a number

| Name | Where | 100 | 1,000 | 100,000 |
| --- | --- | ---: | ---: | ---: |
| `CompactSize` | the network, blocks and transactions | 1 byte | 3 bytes | 5 bytes |
| `VARINT` | the files of nodes | 1 byte | 2 bytes | 3 bytes |
| LEB128 | this crate, for your own formats | 1 byte | 2 bytes | 3 bytes |

The two last ones take seven bits for each byte. They differ in the order of the bytes, and cannot be read for one another. `CompactSize` is in [`primitives`](../primitives/your-own-bytes.md).

## An amount

An amount is written as its digits without the zeros at the end, and the number of these zeros, put together in one number. One bitcoin becomes 9, half a bitcoin 48. Nodes do the same for their coins.

## A script

A template matches only when the script is the same, byte for byte, as its fixed parts around a payload of the right size. So a script that only looks like a template is kept whole, and always comes back exactly.

## Safety

What is read may come from a stranger:

- damaged bytes give an error, and not a panic, and nothing is reserved for a length that was only announced;
- `StreamCursor::read_count` refuses a list longer than the bytes that are left, so that you can loop on it;
- each value has one form, and any other is an error, but for the functions with `padded` in their name;
- a script that is read back can still be anything: it may be a script that nobody can spend.

If bytes make the crate panic or hang, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/compact-encoding), not an issue.

## How it is checked

- Every amount and every number drawn comes back, and every encoding that is read is the one that is written.
- The formats of nodes are compared with files that a node wrote.
- The encodings are frozen: a test holds their bytes, so that a change cannot go unseen.
- A fuzz target for each reader.
