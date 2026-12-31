<!-- title: Errors when packing or reading a stored Bitcoin block -->
<!-- description: The errors of bitcoin2050-block-codec: a block that cannot be packed, a record that is cut or damaged, a position the txid table does not have. -->
# Errors

Every error says in a sentence what is wrong, and its variant lets your program choose what to do:

```rust
use bitcoin2050_block_codec::read_stored_block;

fn main() {
    if let Err(error) = read_stored_block(&[42, 0, 0]) {
        assert_eq!(error.to_string(), "stored block: not a stored block: its first byte is 42");
    }
}
```

## Reading a record: `StoredBlockError`

| Error | It means | Do |
| --- | --- | --- |
| `Record(ChecksumMismatch)` | a byte changed, or the record is cut, or has bytes after it | check the lengths you keep, then get the block again |
| `Record(Truncated)`, `Record(TrailingBytes)` | the same two faults of length, in the record of a small block or of one kept as it is | check the lengths you keep |
| `Record(UnknownRecordVersion)` | no record, or one of a later version | check the place, then the version of the crate |
| `Record(...)`, any other | the record is damaged | get the block again |
| `Packed(...)` | the record is whole, and what it holds is no packed block | it was made by something else: report it if it was this crate |

## Packing: `BlockEncodeError`

| Error | It means | Do |
| --- | --- | --- |
| `NotABlock` | the bytes are not one block | see the position in the error |
| `AboveSizeLimit` | the block has more than 4,000,000 bytes: no node takes one | keep the raw bytes |
| `AmountOutOfRange` | an output of a negative amount, or above 21 million coins: no valid block has one | keep the raw bytes |
| `RoundTripMismatch`, `RoundTripFailed`, `RecordUnreadable` | a fault of the crate, caught before you got anything | keep the raw bytes, and report it |

`store_block` handles them: it stores the bytes as they are, and `layout` says why. Above 4,000,000 bytes alone, it gives an error, `ContentSizeAboveBound`.

## Positions: `PositionError`

| Error | It means | Do |
| --- | --- | --- |
| `PositionMismatch` | your table has another txid at that place | your map of places is wrong |
| `TxidsChecksumMismatch` | the table is not the one the block was written with, or one of the two is damaged | see [When the chain changes](whole-chain.md#when-the-chain-changes) |
| `ReferenceCountMismatch` | not one reference for each txid | give one for each of `external_txids_of`, in order |
| `UnknownHeight`, `UnknownTransaction`, `RankOutOfRange` | the table does not have the block or the transaction | it must hold every block below |
| `GapOutOfRange` | the position is below the first block | the height given is not that of the block |
| `Container`, `TxidStreamNotWhole`, `Leb128`, `ReferenceTruncated`, `TooManyReferences` | the block is damaged, or it is not in the form that the function takes, packed or positioned | check what you gave, then get the block again |
