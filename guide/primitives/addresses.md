<!-- title: Check a Bitcoin address in Rust: bitcoin2050-primitives -->
<!-- description: Decode and check a Bitcoin address in Rust, legacy, segwit or taproot, get the script that pays it, and write an address from a script or a hash. -->
# Check an address

An address has a checksum. One wrong letter, and it is refused:

```rust
use bitcoin2050_primitives::address::{
    AddressError, AddressPrefixes, Bech32Error, decode_destination, encode_destination,
};

fn main() -> Result<(), AddressError> {
    let text = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
    let destination = decode_destination(text, &AddressPrefixes::MAINNET)?;

    // The script to put in the output that pays it, and the address again.
    assert_eq!(destination.script_pubkey().len(), 22);
    assert_eq!(encode_destination(&destination, &AddressPrefixes::MAINNET), text);

    let typo = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdd";
    assert_eq!(
        decode_destination(typo, &AddressPrefixes::MAINNET),
        Err(AddressError::Bech32(Bech32Error::InvalidChecksum)),
    );

    // A good address, of a test network: it is refused here.
    let elsewhere = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";
    if let Err(error) = decode_destination(elsewhere, &AddressPrefixes::MAINNET) {
        println!("{error}");
    }
    Ok(())
}
```

## The networks

| Prefixes | Addresses start with |
| --- | --- |
| `AddressPrefixes::MAINNET` | `1`, `3` or `bc1` |
| `AddressPrefixes::TEST_CHAINS` | `m`, `n`, `2` or `tb1`: testnets and signet |
| `AddressPrefixes::REGTEST` | `m`, `n`, `2` or `bcrt1` |

`AddressPrefixes::of_address` tells an address of the main network from one of a test network. No text tells the testnets and signet apart, and it gives `TEST_CHAINS` for an address of regtest in `m`, `n` or `2`, which are the same there.

## What an address pays to

| `Destination` | Also called | Its address |
| --- | --- | --- |
| `PublicKeyHash` | P2PKH | Base58 |
| `ScriptHash` | P2SH | Base58 |
| `WitnessV0KeyHash`, `WitnessV0ScriptHash` | P2WPKH, P2WSH | Bech32 (BIP173) |
| `WitnessV1Taproot` | P2TR | Bech32m (BIP350) |
| `Anchor` | P2A | Bech32m |
| `WitnessUnknown` | none yet | Bech32m |

`WitnessUnknown` is for a kind of output that no rule reads yet. Nodes accept to pay it, so it decodes. A wallet may prefer to ask its user first.

## Two texts for one address

As nodes do, `decode_destination` skips the spaces around a Base58 address, and takes a Bech32 address written all in capitals. Two texts may then give the same destination. To keep an address, or to compare two, compare the destinations, or write them again with `encode_destination`.

## Base58 for something else

`encode_base58_check_bytes` and `decode_base58_check` do the same for any bytes: extended keys and private keys use that format too.
