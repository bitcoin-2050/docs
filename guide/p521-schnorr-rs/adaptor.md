<!-- title: Adaptor signatures in Rust: an atomic swap on P-521 -->
<!-- description: Pre-sign a message in Rust so that only the holder of a secret can finish the P-521 signature, and learn that secret from it: two payments together, or neither. -->
# Lock a signature to a secret

A signer can give a signature that lacks one number: a **pre-signature**. Whoever knows that number completes it into an ordinary signature. And whoever sees both the pre-signature and the signature learns the number.

Two payments can then depend on each other. To take the first one, somebody publishes a signature, and this signature gives the other side what it needs to take the second. Turn on the feature `adaptor`:

```sh
cargo add bitcoin2050-p521-schnorr --features adaptor
```

## Before you sign

**The secret becomes public.** That is what it is for. Draw a new one for each exchange, and never use a key that holds something: it is a `SecretKey`, so the mistake is easy.

```rust
use std::error::Error;

use bitcoin2050_p521_schnorr::adaptor::PreSignature;
use bitcoin2050_p521_schnorr::{PublicKey, SecretKey};

/// The holder of the secret: checks what the signer sent, and completes it. After an error, it is not
/// what was agreed: do nothing in return.
fn complete(
    received: &[u8],
    signer: &PublicKey,
    message: &[u8],
    secret: &SecretKey,
) -> Result<[u8; 131], Box<dyn Error>> {
    let pre_signature = PreSignature::from_bytes(received)?;
    pre_signature.verify(signer, message, secret.public_key())?;
    Ok(pre_signature.complete(signer, message, secret)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    // Keys and random bytes that anyone can guess: only for an example.
    let signer = SecretKey::from_bytes(&[1; 66])?;
    let secret = SecretKey::from_bytes(&std::array::from_fn::<u8, 66, _>(|place| u8::from(place > 0)))?;
    let message = b"the first payment";

    // The signer has the point of the secret, and not the secret.
    let point = secret.public_key();
    let pre_signature = signer.presign(message, point, &[2; 32])?;

    // The holder of the secret takes the first payment: an ordinary signature is published.
    let signature = complete(&pre_signature.to_bytes(), signer.public_key(), message, &secret)?;
    signer.public_key().verify(message, &signature)?;

    // The signer sees it, learns the secret, and can take the second payment.
    let learned = pre_signature.extract(point, &signature)?;
    assert_eq!(learned.public_key(), point);
    Ok(())
}
```

- **Check a pre-signature before you act on it.** It is good for one key, one message and one point.
- **Make sure that the other side has the secret.** Anybody can send a point whose secret nobody knows. Ask for a signature made with it, for instance.
- **A pre-signature is one step from a signature**: whoever holds the secret can publish at any time.
- **The signer must see the signature** to learn the secret. If it can be published where they do not look, the exchange is broken.

There are proofs of this idea for Schnorr signatures. No proof covers this exact format, on this curve: the draft says what is still open.
