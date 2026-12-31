<!-- title: Hierarchical P-521 keys in Rust: one seed, hardened accounts -->
<!-- description: Derive a tree of P-521 keys from one seed in Rust, give a server the public half to find the addresses alone, and avoid what would reveal the parent key. -->
# Make a tree of keys

One seed to save, and as many keys as you need. A server that only watches can find the public ones by itself, as with [BIP32](https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki). Turn on the feature `derivation`:

```sh
cargo add bitcoin2050-p521-schnorr --features derivation
```

**Not checked here:** where the seed comes from. It must be 32 to 64 random bytes of the system: whoever can guess it has all the keys.

```rust
use std::error::Error;

use bitcoin2050_p521_schnorr::derivation::{ChildIndex, ExtendedPublicKey, ExtendedSecretKey};

const TOO_LARGE: &str = "an index stops at 2^31 - 1";

/// The account 0 of a seed: a hardened level, between what you keep and what you give.
fn account(seed: &[u8]) -> Result<ExtendedSecretKey, Box<dyn Error>> {
    let first = ChildIndex::hardened(0).ok_or(TOO_LARGE)?;
    Ok(ExtendedSecretKey::from_seed(seed)?.derive(&[first])?)
}

/// Where the address `number` is, under an account.
fn path_of(number: u32) -> Result<[ChildIndex; 2], &'static str> {
    let external = ChildIndex::normal(0).ok_or(TOO_LARGE)?;
    Ok([external, ChildIndex::normal(number).ok_or(TOO_LARGE)?])
}

/// The server: the public key of the address `number`, from the 146 bytes that it was given.
fn key_of_address(account: &[u8], number: u32) -> Result<[u8; 66], Box<dyn Error>> {
    let account = ExtendedPublicKey::from_bytes(account)?;
    Ok(account.derive(&path_of(number)?)?.public_key().to_bytes())
}

fn main() -> Result<(), Box<dyn Error>> {
    // A seed that anyone can guess: only for an example.
    let account = account(&[7; 64])?;
    let for_the_server = account.to_public().to_bytes()?;

    let watched = key_of_address(&for_the_server, 42)?;
    let owned = account.derive(&path_of(42)?)?;
    assert_eq!(owned.secret_key().public_key().to_bytes(), watched);
    Ok(())
}
```

## What must never be given away

**Whoever has an extended public key, and the secret key of one of its normal children, computes the secret key of the parent**, and then every other child. It is so in BIP32 too. So:

- give an extended public key only to those who may see all its addresses;
- never give the secret key of a single address to anybody;
- harden the levels between what you give and what you keep, as the account here. Only the secret side has a hardened child.

The 146 bytes that `ExtendedSecretKey::write` gives are as secret as the seed: wipe them.

A key that lost a bit in memory makes no child, and is not written: you get `ComputationFault`. The child would be a good key, on which you could be paid, and that the seed never gives again.

The format is that of the draft, which calls it provisional: do not count on finding your keys again with another version. Keep the number of the draft, `DRAFT`, with the seed.
