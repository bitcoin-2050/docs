<!-- title: Design a compact binary format in Rust with byte streams -->
<!-- description: Group similar values in streams before compressing them, in Rust: write a container, open it again, and get errors that name the stream at fault. -->
# Write many values

Put each kind of value in its own stream before you compress: the similar bytes are then side by side.

```rust
use bitcoin2050_compact_encoding::{StreamCursor, open_container, write_container, write_leb128};

/// The first byte of your format: change it when the format does.
const VERSION: u8 = 1;

struct Payment {
    height: u64,
    key: [u8; 32],
}

fn encode(payments: &[Payment]) -> Vec<u8> {
    let (mut heights, mut keys) = (Vec::new(), Vec::new());
    write_leb128(&mut heights, payments.len() as u64);
    for payment in payments {
        write_leb128(&mut heights, payment.height);
        keys.extend(payment.key);
    }
    write_container(VERSION, &[&heights, &keys])
}

fn decode(bytes: &[u8]) -> Result<Vec<Payment>, Box<dyn std::error::Error>> {
    let [heights, keys] = open_container(bytes, VERSION)?;
    let mut heights = StreamCursor::new("heights", heights);
    let mut keys = StreamCursor::new("keys", keys);
    // Refused when larger than the bytes that are left: you can loop on it.
    let count = heights.read_count()?;
    let mut payments = Vec::new();
    for _ in 0..count {
        payments.push(Payment { height: heights.read_leb128()?, key: keys.read_array()? });
    }
    heights.expect_end()?;
    keys.expect_end()?;
    Ok(payments)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = encode(&[Payment { height: 840_000, key: [7; 32] }]);
    assert_eq!(decode(&bytes)?.first().map(|payment| payment.height), Some(840_000));

    // Cut in the last key: the lengths no longer add up.
    bytes.pop();
    if let Err(error) = decode(&bytes) {
        println!("{error}");
    }
    Ok(())
}
```

## The parts

- `write_container` writes your version, the length of each stream, then the streams. `open_container` gives back as many as you ask for, and refuses the bytes if the lengths do not add up.
- `StreamCursor` reads one of them, and names it in every error: by a text, or by an `enum` of yours.
- `expect_end` says that nothing is left. Call it on each: a stream that has more bytes than you read is a mistake, or a trick.
