<!-- title: Sign and verify with P-521 Schnorr signatures in Rust -->
<!-- description: Draw a P-521 secret key in Rust, sign a message with fresh random bytes, and check a signature you received, with the exact reason of a refusal. -->
# Sign and verify

Make a key, sign a message, and check a signature that somebody sent you.

## Before you sign

The draft can still change: a signature made today may mean nothing tomorrow. And make sure of what you sign: the crate takes any bytes as a message.

```rust
use std::error::Error;
use std::fs::File;
use std::io::{self, Read};

use bitcoin2050_p521_schnorr::{PublicKey, SecretKey, VerificationError, wipe};

/// Fills `bytes` with random ones of the system.
fn draw(bytes: &mut [u8]) -> io::Result<()> {
    File::open("/dev/urandom")?.read_exact(bytes)
}

/// A new key, in a box: it stays in one place, and is wiped there.
fn new_key() -> io::Result<Box<SecretKey>> {
    let mut bytes = [0; 66];
    loop {
        draw(&mut bytes)?;
        // A key has 521 bits: only the lowest bit of the first byte counts.
        if let Some(first) = bytes.first_mut() {
            *first &= 1;
        }
        let drawn = SecretKey::from_bytes(&bytes);
        // These bytes are the key too.
        wipe(&mut bytes);
        // Refused if it is zero or too large. It does not happen in practice: draw again.
        if let Ok(secret_key) = drawn {
            return Ok(Box::new(secret_key));
        }
    }
}

/// Whether this key signed this message. The bytes may come from anybody, with any length.
fn check(key: &[u8], message: &[u8], signature: &[u8]) -> Result<(), Box<dyn Error>> {
    PublicKey::from_bytes(key)?.verify(message, signature)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let secret_key = new_key()?;
    let mut fresh = [0; 32];
    draw(&mut fresh)?;
    let mut signature = secret_key.sign(b"a message to sign", &fresh)?;
    let key = secret_key.public_key().to_bytes();

    // The other side has the 66 bytes of the key, the message, and the 131 bytes.
    check(&key, b"a message to sign", &signature)?;

    if let Some(byte) = signature.last_mut() {
        *byte ^= 1;
    }
    let refusal = check(&key, b"a message to sign", &signature).unwrap_err();
    assert_eq!(refusal.downcast_ref(), Some(&VerificationError::EquationFails));
    Ok(())
}
```

- **Windows has no `/dev/urandom`.** The crate draws no random byte itself: the crate `getrandom` asks the system on Linux, macOS and Windows.
- **Give 32 fresh random bytes to each signature.** They protect against somebody who can disturb or measure the processor. If they are weak, or even zeroes, the key is not given away.
- **The signature is checked before you get it.** If the processor or the memory failed, you get an error, not a signature that could reveal the key.
- **A key cannot be cloned, compared or printed**, so that it does not end in a log. It is wiped when it is dropped.

## Keep a key

The secret key is 66 bytes, the ones given to `SecretKey::from_bytes`: store them, encrypted, and wipe your copy. `SecretKey::write_to` gives them back, for a key that was drawn in the program or that a signature revealed.
