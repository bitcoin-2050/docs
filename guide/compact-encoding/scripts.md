<!-- title: Store Bitcoin output scripts compactly in Rust -->
<!-- description: Write a Bitcoin output script as one code and its hash or key in Rust: 21 bytes for a P2PKH script of 25, and read the exact script back. -->
# Write a script

Nearly every output is one of nine templates. Only the hash or the key changes, so only that is kept, with a code for the rest:

```rust
use bitcoin2050_compact_encoding::{read_output_script, write_output_script};
use bitcoin2050_primitives::ByteReader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // OP_DUP OP_HASH160 <20 bytes> OP_EQUALVERIFY OP_CHECKSIG
    let script = [&[0x76, 0xa9, 0x14][..], &[7; 20], &[0x88, 0xac]].concat();

    let mut bytes = Vec::new();
    write_output_script(&script, &mut bytes);
    assert_eq!(bytes.len(), 1 + 20);

    let mut read_back = Vec::new();
    read_output_script(&mut ByteReader::new(&bytes), &mut read_back)?;
    assert_eq!(read_back, script);
    Ok(())
}
```

A script of no template is written whole, behind its length. It always comes back exactly.

## The templates

| `OutputScriptKind` | Code | Kept |
| --- | ---: | ---: |
| `Verbatim`, any other script | 0 | all of it |
| `PayToPublicKeyHash` | 1 | 20 bytes |
| `PayToScriptHash` | 2 | 20 bytes |
| `PayToWitnessPublicKeyHash` | 3 | 20 bytes |
| `PayToWitnessScriptHash` | 4 | 32 bytes |
| `PayToTaproot` | 5 | 32 bytes |
| `PayToEvenCompressedKey`, `PayToOddCompressedKey` | 6, 7 | 32 bytes |
| `PayToUncompressedKey` | 8 | 64 bytes |
| `PayToAnchor` | 9 | nothing |

## The code apart from the hash

Codes repeat, hashes do not. If you compress afterwards, put them in two streams:

```rust
use bitcoin2050_compact_encoding::{
    OutputScriptKind, PayloadSizeMismatch, append_output_script, classify_output_script,
};

fn rebuild(kind: OutputScriptKind, stored_bytes: &[u8]) -> Result<Vec<u8>, PayloadSizeMismatch> {
    let mut script = Vec::new();
    append_output_script(kind, stored_bytes, &mut script)?;
    Ok(script)
}

fn main() {
    let script = [&[0x00, 0x14][..], &[7; 20]].concat();
    let classified = classify_output_script(&script);
    assert_eq!(classified.kind, OutputScriptKind::PayToWitnessPublicKeyHash);
    assert_eq!(classified.stored_bytes, [7; 20]);

    // Later, from the code and the 20 bytes.
    assert_eq!(rebuild(classified.kind, classified.stored_bytes).as_ref(), Ok(&script));

    // A hash with one byte missing would make a script that nobody can spend.
    assert!(rebuild(classified.kind, &[7; 19]).is_err());
}
```

`payload_size_bytes` says how many bytes to read back for a kind. For `Verbatim` it cannot: write the length yourself. `read_output_script`, above, does all of it for you.
