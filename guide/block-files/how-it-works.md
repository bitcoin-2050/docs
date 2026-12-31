<!-- title: The format of Bitcoin blk.dat files, and how to order them -->
<!-- description: The frame of each block in a blk*.dat file, the xor.dat mask, how the order of the chain is rebuilt from the headers, and what hostile files cannot do. -->
# How it works

## The format

A file is a list of blocks, one after the other:

| Bytes | What they are |
| ---: | --- |
| 4 | the network: the same four bytes that start its messages |
| 4 | the size of the block, little-endian |
| that many | the block, as peers send it |

Since version 28.0, a node that starts anew also draws eight random bytes, writes them in `xor.dat`, and combines them with every byte of its files. This is a mask against antivirus programs, not a secret: see [`obfuscation`](../obfuscation/README.md).

## The coins that a block spent

Each `blk` file has a `rev` file of the same number, with the same frame and the same mask:

| Bytes | What they are |
| ---: | --- |
| 4 | the network |
| 4 | the size of the coins, little-endian |
| that many | the coins that the block spent, transaction by transaction |
| 32 | a checksum: SHA-256, twice, of the hash of the block before and of the coins |

## The order

Blocks are written when they arrive. During the first synchronisation a node asks many peers at once, so the order is only roughly that of the chain.

Each header names the block before it. The crate reads all the headers, links them, and keeps the branch with the most work of each tree, as a node does: a few blocks that were hard to find win over many easy ones. Of two branches with as much, it keeps the one whose blocks were all there first, and a node stays on that one too. The rest are the stale blocks. It does not read the index of the node, which only the node can keep right.

The work comes from the target that each header states. A header in which a byte has changed no longer has the hash that the next block names: `NodeChain::open` looks for it, and says where it is. For the last block, which none follows, it checks the work. The rest of a block is not read there: see [What a scan does not see](damaged-files.md#what-a-scan-does-not-see).

## Reading while the node writes

The length of a file is taken once, at the start of its scan. What the node adds later is not seen, but for a block that is only half written: the scan waits for its end, two seconds at most. A file that the node deletes meanwhile gives `Unreadable`.

## Safety

- **The files are only read**: nothing is written, locked or renamed.
- **Sizes are compared with the limits of the network** before any memory is reserved. A frame that announces a gigabyte is damage, not a block.
- **A file made to harm** gives an error with a position, and not a panic.
- **What you get is not validated.** Whoever can write in the directory can put any block there.

If a file makes the crate panic or hang, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/block-files), not an issue.

## How it is checked

- Small directories with blocks out of order, masked and plain, with a stale block, a hole, a copy.
- Damage of each kind, reported at its exact position: a wrong network, a wrong key, a cut file, an absurd size.
- Files written then read back, for drawn blocks and keys.
- The files of a node, 231 blocks: the coins read for each block are those found by following the chain from its first block.
- A fuzz target for the scan of a file.
