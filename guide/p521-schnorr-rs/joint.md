<!-- title: MuSig2 on P-521 in Rust: sign together under one key -->
<!-- description: Make one P-521 Schnorr signature with several keys in Rust: groups, nonces that sign once, sessions and shares, and how the member who cheats is named. -->
# Sign together

Several keys make one signature, of 131 bytes, under one joint key. It is checked as any other, and nobody can tell from it that several people signed. **Everybody must sign**. If a part of you is enough, see [Let some of you sign](threshold.md).

The method is MuSig2, as Bitcoin uses it on its own curve ([BIP327](https://github.com/bitcoin/bips/blob/master/bip-0327.mediawiki)). The format is that of the draft. Turn on the feature `musig2`:

```sh
cargo add bitcoin2050-p521-schnorr --features musig2
```

## Before you sign

**A nonce signs once.** Two shares made with the same one give the secret key away. The crate wipes a nonce as soon as it has served, but it cannot see a copy of the whole machine: never restart from a snapshot taken in the middle of a signature.

Here two members sign on the same machine. In real life, each does its part at home, and only what travels leaves it: its public key, its public nonce of 132 bytes, its share of 66. None of them is a secret.

```rust
use std::error::Error;
use std::fs::File;
use std::io::Read;

use bitcoin2050_p521_schnorr::musig2::{
    Group, NoncePurpose, PublicNonce, SecretNonce, Session, SignatureShare,
};
use bitcoin2050_p521_schnorr::{PublicKey, SecretKey};

/// First round, at the place of a member: its nonce for this message, and for nothing else.
fn draw_nonce(
    secret_key: &SecretKey,
    group: &Group<'_>,
    message: &[u8],
) -> Result<SecretNonce, Box<dyn Error>> {
    let mut fresh = [0; 32];
    File::open("/dev/urandom")?.read_exact(&mut fresh)?;
    let purpose = NoncePurpose::Message { group, message };
    Ok(SecretNonce::generate(secret_key, purpose, &mut fresh)?)
}

/// Second round, at the place of a member: its share, once it has the public nonce of everybody.
fn make_share(
    secret_key: &SecretKey,
    mut secret_nonce: SecretNonce,
    group: &Group<'_>,
    public_nonces: &[PublicNonce],
    message: &[u8],
) -> Result<SignatureShare, Box<dyn Error>> {
    let session = Session::start(group, public_nonces, message)?;
    Ok(session.sign_share(&mut secret_nonce, secret_key)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    // Keys that anyone can guess: only for an example.
    let alice = SecretKey::from_bytes(&[1; 66])?;
    let bob = SecretKey::from_bytes(&std::array::from_fn::<u8, 66, _>(|place| u8::from(place > 0)))?;
    let message = b"we both agree";

    // Everybody makes the same group: the same keys, in the same order.
    let keys: [PublicKey; 2] = [*alice.public_key(), *bob.public_key()];
    let group = Group::from_keys(&keys)?;

    let alice_nonce = draw_nonce(&alice, &group, message)?;
    let bob_nonce = draw_nonce(&bob, &group, message)?;
    let public_nonces = [alice_nonce.public_nonce(), bob_nonce.public_nonce()];

    let shares = [
        make_share(&alice, alice_nonce, &group, &public_nonces, message)?,
        make_share(&bob, bob_nonce, &group, &public_nonces, message)?,
    ];

    // Anybody joins the shares.
    let signature = Session::start(&group, &public_nonces, message)?.combine(&shares)?;
    group.public_key().verify(message, &signature)?;
    Ok(())
}
```

`PublicNonce` and `SignatureShare` have `to_bytes` to send them, and `from_bytes` for what the others sent. The bytes are judged when the session starts, and when the shares are joined.

- **The order of the keys counts.** Another order is another joint key. `sort_keys` gives everybody the same one.
- **Know whose keys they are.** If two of them belong to the same person, the crate cannot tell.
- **Somebody who does not answer blocks the signature.** Whoever sends something bad is named by their place in the group. One case to know: when two nonces are the same, the second of the two is named, and the copy may be the first.
- To save a round, draw the nonces before the message is known, with `NoncePurpose::Group`. When you know it, use the purpose of the example.

MuSig2 has a proof by its authors. No proof covers this exact format, on this curve: the draft says what is still open.
