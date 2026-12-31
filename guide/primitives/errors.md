<!-- title: Why a Bitcoin block or an address does not decode -->
<!-- description: The errors of bitcoin2050-primitives: why a block, a transaction or an address does not decode, the position of the fault, and what to do. -->
# Errors

## A block or a transaction

`DecodeError` has two fields: `kind`, which says why, and `position_bytes`, which says where, from the first byte of the input.

```rust
use bitcoin2050_primitives::{DecodeErrorKind, Transaction};

fn main() {
    // A version, then nothing.
    if let Err(error) = Transaction::decode_exact(&[1, 0, 0, 0]) {
        assert_eq!(error.position_bytes, 4);
        assert!(matches!(error.kind, DecodeErrorKind::UnexpectedEnd { .. }));
        println!("{error}");
    }
}
```

| `DecodeErrorKind` | It means | Do |
| --- | --- | --- |
| `UnexpectedEnd` | the bytes stop too early | if they come from a file or a connection, read more; else refuse them |
| `TrailingBytes` | something follows the value | see if two things were put together, or take `decode` |
| `NonCanonicalCompactSize` | a number is written longer than needed | refuse: no node accepts it |
| `SizeOrCountAboveLimit` | a size or a count is above 32 MiB | refuse |
| `SuperfluousWitnessRecord` | the mark of segwit, and no witness | refuse |
| `UnknownTransactionOptionalData` | a flag that nobody knows | refuse |
| `RangeNotRead` | a fault of the decoder, not of the bytes | report it |

Bytes that are cut and bytes that are wrong look alike: hexadecimal that lost its last line gives `UnexpectedEnd` too.

## An address

| `AddressError` | It means |
| --- | --- |
| `Bech32` | a `bc1` address with a wrong letter, a wrong case or a wrong length: the variant inside says which |
| `WrongPrefix` | a good address, of another network |
| `NotBase58` | no address at all |
| `Base58ChecksumOrLength` | an old address with a wrong letter, or cut |
| `UnsupportedBase58Version` | an old address of another network, or something else in Base58 |
| `Base58HashLength` | the right version, but not 20 bytes |
| `Version0NeedsBech32`, `Version1NeedsBech32m` | the checksum is that of the other kind |
| `EmptyBech32Data`, `InvalidPadding` | the text is Bech32, but holds no address |
| `Version0ProgramSize`, `ProgramSize`, `InvalidWitnessVersion` | no output can be paid that way |

Whatever the variant, do not pay. Show the message to the person who typed the address: it says what is wrong.

## A hash

Parsing a `Txid` or a `BlockHash` gives a `ParseHashError`: `WrongLength` when the text does not have 64 characters, `NotHexadecimal` with the position of the first wrong one.
