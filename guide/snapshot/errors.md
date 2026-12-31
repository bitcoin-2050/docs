<!-- title: Why a Bitcoin UTXO snapshot is refused: errors explained -->
<!-- description: The errors of bitcoin2050-snapshot when a UTXO snapshot is cut, damaged, of another network or false, each with its position in the file. -->
# Errors

## Reading: `ReadError`

Each has the place of the fault, `offset_bytes`, from the start of the file.

| Error | It means |
| --- | --- |
| `Metadata` | the start of the file is wrong: see below |
| `UnexpectedEnd` | the file is cut: the download or the copy is not finished |
| `TrailingBytes` | something follows the last coin |
| `GroupLargerThanRemaining` | a transaction has more coins than the file has left to give |
| `TooManyEmptyGroups` | more transactions without a coin than coins, as in a file of zeros |
| `NonCanonicalCompactSize`, `CompactSizeAboveLimit`, `VarIntAboveWidth` | a number that no node writes |
| `AmountOutOfRange` | an amount above 21 million coins |
| `SourceFailed` | the disk or the connection failed |
| `UnexpectedPrimitiveError`, `BufferAccountingDefect` | a fault of the crate: report it |

| `MetadataError` | It means |
| --- | --- |
| `BadMagic` | this is no snapshot: often a page of a website saved instead of the file |
| `UnsupportedVersion` | an older or a newer format: make the snapshot again with a recent node |
| `UnknownNetwork` | a network the crate does not know |
| `Truncated` | fewer than 51 bytes |

For all of them, get the file again.

## Checking: `VerifyError`

| Error | It means | Do |
| --- | --- | --- |
| `NetworkMismatch`, `BaseBlockMismatch` | the file is of another network, or of another block | take the anchor of that block |
| `HashMismatch` | the coins are not those of the block | throw the file away |
| `Content` | a coin that no set can hold | throw the file away |
| `Read` | the file does not read | see above |
| `Hash` | the coins are not in order | throw the file away |

`HashMismatch` comes at the very end, once every coin was read. It does not say which one is wrong: nothing can.

When several threads go through the parts of a `SnapshotFile`, after its check, the error is a `SnapshotFileError`: `Read` when the file is no longer the one that was checked, or cannot be read, `Store` when the store refuses a coin.

## Checking a store: `StoredSetError`

| Error | It means | Do |
| --- | --- | --- |
| `HashMismatch` | the coins in the store are not those of the anchor: the file changed after its check | remove the directory, and load again |
| `Store` | the store cannot be read | see [the errors of the store](../utxo-store/errors.md) |
| `Coin` | the store holds a coin that no set can have | remove the directory |

## Writing: `ExportError`

| Error | It means | Do |
| --- | --- | --- |
| `CoinRefused` | a coin that no reader takes: out of order, there twice, too large, impossible to spend | the error inside says which |
| `HeightAboveLimit` | a height that does not fit in 31 bits | look at where the coin comes from |
| `CoinCountMismatch` | you did not write as many coins as announced | count them again |
| `UnknownNetwork` | no snapshot can name this network | |
| `OutputFailed` | the disk refused | its `kind` tells a full disk from a closed pipe |
