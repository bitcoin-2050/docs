<!-- title: Errors when reading Bitcoin blk.dat files, and what to do -->
<!-- description: WrongMagic, TruncatedRecord, HashMismatch and the other errors of bitcoin2050-block-files: what each says of the files of a node, and what to do. -->
# Errors

## Opening a chain

`NodeChain::open` gives a `NodeChainError`.

| `NodeChainError` | It means | Do |
| --- | --- | --- |
| `Directory` | the folder cannot be opened | see `DirectoryError` below |
| `NoBlockFile` | the folder has no `blk` file | give the folder `blocks` of the node |
| `OtherNetwork` | the files are those of another network, or `xor.dat` is missing or that of another node | check both |
| `Damaged` | a file is damaged: the blocks after it would be missing | see `ScanErrorKind` below; try again if the node is running |
| `LastFileMissing` | the last `blk` file is not there, and the `rev` file that goes with it is | copy the folder again |
| `NotWhole` | the blocks do not make one chain from the first one: the node deletes its old blocks, is still downloading, or a file is missing | [read the pieces](go-through-the-chain.md#one-piece-or-several) |

## Opening the directory

| `DirectoryError` | It means | Do |
| --- | --- | --- |
| `Unlistable` | the directory does not exist, or you may not read it | check the path: it ends with `blocks`; a node may run as another user |
| `ObfuscationKey` | `xor.dat` is damaged | take it again from the node: without it, this crate reads nothing |

A directory without `xor.dat` is fine: its files have no mask. If they do have one, and the file was forgotten in the copy, `WrongMagic` at position 0 says it.

## Scanning a file

They are in `FileEnd::Damaged`, with the file and the position of the block at fault.

| `ScanErrorKind` | It means | Do |
| --- | --- | --- |
| `WrongMagic` | another network, another key, or damaged bytes | at position 0, check the network and `xor.dat`; later, the file is damaged there |
| `ChangedHeader` | a byte of the header of this block has changed: its hash is no longer the one that the next block names, or has not its work | copy the file again, or ask a peer for this block. The blocks after it are given all the same |
| `TruncatedRecord` | the file ends inside a block | the copy is not finished, or the file was cut |
| `BlockSizeOutOfRange` | a size that no block has | the file is damaged there |
| `NoBlockOfThatSize` | the size has changed: there is no block of that size here, and none follows | the file is damaged there |
| `UndoSizeOutOfRange` | the same, in an undo file | the file is damaged there |
| `Unreadable` | the system refused | see `reason`: the node may have deleted the file |

`FileEnd::Leftover` is no error: after a power cut, a node writes over the end of its last file, and older blocks stay behind the new ones, the first of them cut. The blocks before are all there. The scan says so only when it can prove it: these are the very bytes of blocks that it holds, or the undo file shows that no block ever followed the last one, and no height is missing between that one and the blocks left behind. Anything else that cannot be read is `Damaged`.

Do not repair a file of a node by hand: its index would not follow. Let the node build its files again.

## Reading a block

`DeliveryError` holds the place of the block, and `damaged_offset_bytes` the position of the fault in the file when there is one.

| `DeliveryErrorKind` | It means | Do |
| --- | --- | --- |
| `Unreadable` | the file is gone, or the disk fails | scan again if the node is running |
| `HashMismatch` | the file changed since the scan | scan again |
| `Undecodable` | the header is right, the rest is damaged | the position says where |
| `BlockSizeOutOfRange` | a place you built by hand is wrong | take the places from a scan |

## Reading the coins that a block spent

`UndoError` holds the hash of the block and the number of its file.

| `UndoErrorKind` | It means | Do |
| --- | --- | --- |
| `NoRecord` | the node never had the block in its chain, or its record is damaged | nothing for a block that lost, or that a running node has just received |
| `DamagedFile` | the file is damaged before the record of the block | the position says where: the records before it are still read |
| `Unreadable` | there is no such file, or the disk fails | a node that deletes its old blocks deletes this file with them |
| `BlockUnreadable` | the block itself could not be read | see `Reading a block` above |
| `Undecodable` | the checksum is right and the coins make no sense | the record was not written by a node |
| `SeveralRecords` | two blocks follow the same one, each may have written either record, and nothing in the blocks tells them apart | read the coins from another node, or follow the chain from its first block |
| `RecordClaimedByTwoBlocks` | two blocks follow the same one, the file has one record for both, and nothing in it says whose it is | wait for the next block: its own record tells which of the two the node had on its chain. A block that lost may never have had one |

## Writing a frame

- `RecordError::BlockSizeOutOfRange`: the block has fewer than 80 bytes, or more than 4,000,000.
- `UndoSizeError`: the coins take no byte at all, or more than any block can spend.
