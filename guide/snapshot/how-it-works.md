<!-- title: The format of a Bitcoin UTXO snapshot, and hash_serialized_3 -->
<!-- description: The bytes of a dumptxoutset file: metadata, coins by transaction, compressed amounts and scripts, their database order, and the hash of the whole set. -->
# How it works

## The file

It starts with 51 bytes:

| Bytes | What they are |
| ---: | --- |
| 5 | `utxo`, then `0xff` |
| 2 | the version of the format: 2 |
| 4 | the network: the bytes that start its messages |
| 32 | the block after which these are the coins |
| 8 | how many coins follow |

Then the coins, one transaction after the other: its txid, how many of its outputs are unspent, and for each of them its number, the height of the block that made it with a mark for a coinbase, its amount and its script. The amounts and the scripts are in the short forms that nodes use in their database: see [`compact-encoding`](../compact-encoding/README.md).

## The order

The file has the order of the database of a node: by txid, then by the bytes of the number of the output, written in a form of variable length. From output 16,512 on, that is no longer the order of the numbers. `compare_in_database_order` is that order.

A coin that is not strictly after the one before is refused. So no coin can come twice.

## The hash

It is what a node calls `hash_serialized_3`: SHA-256, twice, of every coin one after the other, by txid then by number. The coins of a transaction are put back in the order of their numbers first, one transaction at a time, so no more than one is in memory.

A change in any coin changes the hash. Nobody knows how to make another set of coins with the same one.

## How it is checked

- **Two files made by a node**, with every kind of script it keeps in a short form, and a transaction of 16,600 outputs. They give the hash of the node, and are written back to the same bytes.
- **Five blocks between them**: applied to the first set, they give the second one. Undone, they give the first one again.
- **Hostile files**: each number too long, too large or cut, coins out of order, amounts that would wrap.
- **A fuzz target** for the reader.
