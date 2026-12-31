<!-- title: Generate a SHRINCS key, sign and verify in Rust, without state -->
<!-- description: Make a post-quantum SHRINCS key from system randomness in Rust, sign a message on 5,777 bytes with no state to keep, choose the tree of the key, and verify. -->
# Sign and verify

This way needs no memory of what was signed before. The signature takes 5,777 bytes.

## Before you sign

The scheme is a draft: a signature made today may mean nothing tomorrow. For the key and its state, see [Keep the key and its state safe](safety.md).

```rust
use std::error::Error;
use std::fs::File;
use std::io::Read;

use bitcoin2050_shrincs::{
    FxmssStructure, SecretKey, TreeShape, VerifyError, generate_keys, sign_stateless, verify,
};

/// A new key, which can also make 32 short signatures.
fn new_key() -> Result<SecretKey, Box<dyn Error>> {
    let mut seed = [0; 48];
    File::open("/dev/urandom")?.read_exact(&mut seed)?;
    let secret_key = generate_keys(&seed, FxmssStructure::new(TreeShape::Unbalanced, 31)?);
    // The seed gives the key: overwrite it. `black_box` keeps the compiler from removing this.
    seed.fill(0);
    std::hint::black_box(&seed);
    Ok(secret_key)
}

fn main() -> Result<(), Box<dyn Error>> {
    let secret_key = new_key()?;
    let signature = sign_stateless(b"a message to sign", b"", &secret_key, None)?;
    let public_key = secret_key.public_key().to_bytes();

    // The other side has the 48 bytes of the key, the message, and the signature.
    verify(b"a message to sign", signature.as_bytes(), b"", &public_key)?;

    let refusal = verify(b"another message", signature.as_bytes(), b"", &public_key);
    assert!(matches!(refusal, Err(VerifyError::StatelessRootMismatch)));
    Ok(())
}
```

`verify` takes both kinds of signatures, and any bytes of any length.

Windows has no `/dev/urandom`. The crate draws no random byte itself: the crate `getrandom` asks the system on Linux, macOS and Windows.

The empty `b""` is the context: up to 255 bytes that say what the signature is for. It is signed too. A signature made for "login" is refused for "payment", even if the message is the same.

## The shape of the key

The structure says how many [short signatures](stateful.md) the key has. You cannot change it later.

- `TreeShape::Unbalanced`, with a depth from 1 to 255: depth + 1 signatures. The first has 548 bytes, and each one about 16 more than the one before.
- `TreeShape::Balanced`, with a depth from 1 to 32: 2 to the power of the depth, all of the same size: at a depth of 16, 65,536 signatures of 789 bytes. Making the key costs about 522 × 2^depth compressions of SHA-256, once, and so does each signature, unless a [`Signer`](stateful.md) keeps the tree: up to a depth of 16, a signature then takes microseconds.

`signature_budget` gives the number.

## Keep a key

`SecretKey::write_to` writes its 82 bytes where you ask. Store them encrypted, then overwrite them with `wipe`. When you read a key back, or receive one, call `is_consistent_with` before you use it, as the BIP requires. This costs as much as making the key.
