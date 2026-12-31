<!-- title: LEB128 numbers and compressed Bitcoin amounts in Rust -->
<!-- description: Write a number in as few bytes as it needs, and a round Bitcoin amount in one to three bytes instead of eight, in Rust, and read both back exactly. -->
# Write numbers and amounts

A number takes one byte up to 127, two up to 16,383, three up to 2,097,151, and so on. This is LEB128, the writing of the numbers of WebAssembly, of DWARF, and of Protocol Buffers, which calls it "varint". A round amount, once compressed, is a small number too.

```rust
use bitcoin2050_compact_encoding::{
    ByteReader, compress_amount, decompress_amount, read_leb128, write_leb128,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    write_leb128(&mut bytes, 965_001);
    assert_eq!(bytes.len(), 3);

    // Half a bitcoin, in satoshis, becomes 48: one byte in place of eight.
    let compressed = compress_amount(50_000_000)?;
    assert_eq!(compressed, 48);
    write_leb128(&mut bytes, compressed);
    assert_eq!(bytes.len(), 3 + 1);

    let mut reader = ByteReader::new(&bytes);
    assert_eq!(read_leb128(&mut reader)?, 965_001);
    assert_eq!(decompress_amount(read_leb128(&mut reader)?)?, 50_000_000);

    // More than 21 million coins is not an amount.
    assert!(compress_amount(u64::MAX).is_err());
    Ok(())
}
```

## Good to know

- An amount that is not round, such as 12,345,678 satoshis, gets a little larger once compressed. In the blocks of 2016 the round ones win: compressed amounts take 7 % fewer bytes. In recent blocks they do not: write the satoshis as they are, with `write_leb128`, which takes 6 % fewer bytes and less time.
- `decompress_amount` refuses what `compress_amount` never gives. Some numbers would come back as an amount that looks good, once the first bits are lost: here they are an error.
- There is one way to write a number. A longer one is refused when it is read, so that two different writings are never the same number. Compilers of WebAssembly and others write longer ones: read them with `read_padded_leb128`.
- A number that may be negative goes through `zigzag` first, and `unzigzag` gives it back: -1 then takes one byte, and not ten. For the files of WebAssembly and DWARF, which write theirs in another way, take `write_signed_leb128` and `read_signed_leb128`.
- `read_leb128_from` takes the next number of a file, `None` at its end. Put a `BufReader` around the file: it is read byte by byte.
- After an error, the reader is where it was. When bytes come in pieces, keep what is unread, add the next piece, and read again.
