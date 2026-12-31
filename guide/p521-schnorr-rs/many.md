<!-- title: Verify many P-521 Schnorr signatures at once in Rust -->
<!-- description: Batch verification of P-521 Schnorr signatures in Rust with verify_batch: which signature is bad, why the weights must be random, and what a stranger can cost. -->
# Verify many signatures at once

From 64 signatures on, one call for all of them is faster than one call for each. If one is bad, you learn which:

**Not checked here:** who the keys belong to, and whether these messages are the ones you expect. A batch says that each key signed its message, and nothing else.

```rust
use std::error::Error;
use std::fs::File;
use std::io::Read;

use bitcoin2050_p521_schnorr::{
    BatchError, BatchItem, PublicKey, SecretKey, WeightSourceError, verify_batch,
};

/// What somebody sent: a message and its signature.
struct Received {
    message: Vec<u8>,
    signature: Vec<u8>,
}

/// Checks everything that `key` signed.
fn check_all(key: &PublicKey, received: &[Received]) -> Result<(), BatchError> {
    let items: Vec<BatchItem<'_>> = received
        .iter()
        .map(|each| BatchItem {
            public_key: key,
            message: &each.message,
            signature: &each.signature,
        })
        .collect();
    // Opened once. If the system has no such file, no weight is drawn, and nothing passes.
    let mut random = File::open("/dev/urandom").ok();
    verify_batch(&items, |weight| {
        let source = random.as_mut().ok_or(WeightSourceError)?;
        source.read_exact(weight).map_err(|_| WeightSourceError)
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    // A key that anyone can guess: only for an example.
    let secret_key = SecretKey::from_bytes(&[1; 66])?;
    let mut received = Vec::new();
    for number in 0..100_u32 {
        let message = number.to_le_bytes().to_vec();
        let signature = secret_key.sign(&message, &[0; 32])?.to_vec();
        received.push(Received { message, signature });
    }
    check_all(secret_key.public_key(), &received)?;

    if let Some(changed) = received.get_mut(42) {
        changed.message.push(0);
    }
    let refusal = check_all(secret_key.public_key(), &received);
    assert!(matches!(refusal, Err(BatchError::InvalidSignature { index: 42, .. })));
    Ok(())
}
```

**The random bytes must come from the system.** With bytes that can be guessed, somebody can build false signatures that pass together.

- If a batch does not pass, it is checked again one by one. The refusal then names a signature that is bad on its own. It is not always the first bad one.
- Somebody who sends you one bad signature on purpose makes you do up to twice the work. If your signatures come from strangers, group them by who sent them.
- Below 64 signatures, they are checked one by one, and no random byte is drawn.
- A batch of nothing is an error, `BatchError::Empty`, and not a success.
