<!-- title: Tweak a P-521 key in Rust: commit to a contract or a tree -->
<!-- description: Make a P-521 public key that commits to data in Rust, prove it later, and sign for it with the secret key of its owner: an idea of Taproot, in our own format. -->
# Put data in a key

A key can hold a promise: the terms of a contract, the root of a tree of conditions. From outside it is a key like any other. Whoever knows the key it was made from, and the data, can check it. This is the idea of Taproot ([BIP341](https://github.com/bitcoin/bips/blob/master/bip-0341.mediawiki)).

Turn on the feature `tweak`:

```sh
cargo add bitcoin2050-p521-schnorr --features tweak
```

**Not checked here:** the internal key. A commitment shows that the data was put in this key, not that its owner is the one you think.

```rust
use std::error::Error;

use bitcoin2050_p521_schnorr::tweak::TweakError;
use bitcoin2050_p521_schnorr::{PublicKey, SecretKey};

/// Checks that `key` was made from `internal_key` and this data. The keys may come from anybody.
fn check_promise(key: &[u8], internal_key: &[u8], data: &[u8]) -> Result<(), Box<dyn Error>> {
    let key = PublicKey::from_bytes(key)?;
    key.verify_commitment(&PublicKey::from_bytes(internal_key)?, data)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    // A key that anyone can guess: only for an example.
    let owner = SecretKey::from_bytes(&[1; 66])?;
    let terms = b"Alice pays Bob on Monday";

    // Anyone can make the key that holds the terms.
    let promise = owner.public_key().commit(terms)?;
    let (key, internal_key) = (promise.to_bytes(), owner.public_key().to_bytes());
    check_promise(&key, &internal_key, terms)?;

    let refusal = check_promise(&key, &internal_key, b"Alice pays Bob on Friday").unwrap_err();
    assert_eq!(refusal.downcast_ref(), Some(&TweakError::CommitmentDoesNotMatch));

    // Only the owner can sign for it.
    let signature = owner.commit(terms)?.sign(b"a message", &[0; 32])?;
    promise.verify(b"a message", &signature)?;
    Ok(())
}
```

**This format is ours.** No public text defines a commitment inside a P-521 key, so no other library knows this one, but for [the one in C](../p521-schnorr/commitments.md).

- Nobody can find other data for the same key, not even its owner.
- **The data is not hidden.** If there is little to guess, anybody can try it all. Add 32 random bytes to it if it must stay secret.
- Whoever knows the data, the internal key, and the secret of the committed key, knows the secret of the internal key.

`add_raw_tweak` adds a number of yours to a key, for protocols that make their own numbers. **It commits to nothing**: showing the number proves nothing.
