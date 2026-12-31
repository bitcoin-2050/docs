<!-- title: FROST on P-521 in Rust: some of the members sign for all -->
<!-- description: Share one P-521 key between several members in Rust, so that any two of three sign: the dealer, the parts, the two rounds of FROST, and a key without a dealer. -->
# Let some of you sign

One key is shared between several members, and any two of three sign for all, or any five of nine. Fewer sign nothing, and learn nothing of the key. The signature is an ordinary one of 131 bytes, and nobody can tell from it who signed.

The method is FROST ([RFC 9591](https://www.rfc-editor.org/rfc/rfc9591)). **The RFC says nothing of the curve P-521: the format is ours, and no other program speaks it**, except the same library [in C](../p521-schnorr/threshold.md). It can change in another major version. Turn on the feature `frost`:

```sh
cargo add bitcoin2050-p521-schnorr --features frost
```

## Before you sign

- **The dealer has the whole key for a moment**, and nothing can show that they forgot it. [Without a dealer](#without-a-dealer), nobody ever has it.
- **A nonce signs once.** Two shares made with the same one give the member's part of the key away. The crate wipes a nonce as soon as it has served, but it cannot see a copy of the whole machine: never restart from a snapshot taken in the middle of a signature.
- **Read the message.** A member signs for all, and whoever asks for the shares chooses it.

Here everybody is on the same machine. In real life, each does their part at home. What the dealer sends to a member is a secret. The public nonces, of 132 bytes, and the shares of the signature, of 66, are not.

```rust
use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::num::NonZeroU16;

use bitcoin2050_p521_schnorr::frost::{
    FRESH_BYTES, Group, KeyShare, SECRET_SHARE_BYTES, SecretNonce, Session, SignatureShare, Signer,
    deal_share,
};
use bitcoin2050_p521_schnorr::{SecretKey, wipe};

/// The dealer makes the part of a member, and sends it in secret. The member checks it before keeping
/// it: a part that does not match the commitment is refused.
fn give_a_part(
    dealer_keys: &[SecretKey],
    group: &Group<'_>,
    number: u16,
) -> Result<KeyShare, Box<dyn Error>> {
    let identifier = NonZeroU16::new(number).ok_or("no member has the number 0")?;
    let mut secret_share = [0; SECRET_SHARE_BYTES];
    deal_share(&mut secret_share, dealer_keys, identifier)?;
    let kept = KeyShare::accept(group, identifier, &secret_share);
    wipe(&mut secret_share);
    Ok(kept?)
}

/// First round, at the place of a signer: its nonce, and the part to send.
fn draw_nonce(key_share: &KeyShare) -> Result<(SecretNonce, Signer), Box<dyn Error>> {
    let mut fresh = [0; FRESH_BYTES];
    File::open("/dev/urandom")?.read_exact(&mut fresh)?;
    let secret_nonce = SecretNonce::generate(key_share, &mut fresh)?;
    let to_send = Signer {
        identifier: key_share.identifier(),
        public_nonce: secret_nonce.public_nonce(),
    };
    Ok((secret_nonce, to_send))
}

/// Second round, at the place of a signer: its share, once it has the nonce of all the signers.
fn make_share(
    key_share: &KeyShare,
    mut secret_nonce: SecretNonce,
    group: &Group<'_>,
    signers: &[Signer],
    message: &[u8],
) -> Result<SignatureShare, Box<dyn Error>> {
    let session = Session::start(group, signers, message)?;
    Ok(session.sign_share(&mut secret_nonce, key_share)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    // As many keys as it takes signers. The first one is the key of the group. Anyone can guess these:
    // only for an example.
    let dealer_keys = [
        SecretKey::from_bytes(&[1; 66])?,
        SecretKey::from_bytes(&std::array::from_fn::<u8, 66, _>(|place| u8::from(place > 0)))?,
    ];
    // Their public keys: the commitment, which everybody receives.
    let commitment = dealer_keys.each_ref().map(|key| *key.public_key());
    let group = Group::from_commitment(&commitment)?;

    let first = give_a_part(&dealer_keys, &group, 1)?;
    let _second = give_a_part(&dealer_keys, &group, 2)?;
    let third = give_a_part(&dealer_keys, &group, 3)?;
    // Whoever has these keys has the key of the group: the dealer forgets them now.
    drop(dealer_keys);

    // The members 1 and 3 sign. The member 2 is away.
    let message = b"two of us agree";
    let (first_nonce, first_sent) = draw_nonce(&first)?;
    let (third_nonce, third_sent) = draw_nonce(&third)?;
    let signers = [first_sent, third_sent];
    let shares = [
        make_share(&first, first_nonce, &group, &signers, message)?,
        make_share(&third, third_nonce, &group, &signers, message)?,
    ];

    // Anybody joins the shares.
    let signature = Session::start(&group, &signers, message)?.combine(&shares)?;
    group.public_key().verify(message, &signature)?;
    Ok(())
}
```

## What to know

- **Compare the hash of the group.** Before they use their parts, the members compare what `Group::hash` gives each of them. With different commitments, a dealer who cheats gives parts that do not belong together.
- **The signers go in the order of their numbers**, and all have the same list.
- **Somebody who does not answer blocks the signature.** Start again with another member, and with new nonces. A bad share is named by its place in the list of the signers, counted from 0: the member is `signers[index].identifier`.
- **Keep your share for the day when you sign.** `KeyShare::write_secret` writes its 66 bytes, unless the memory lost a bit of it, and `KeyShare::accept` makes it again from them, with the same group. Keep them as you keep a key.
- **As many members as the threshold, if they agree, have the key.** And with fewer than that left, the key is lost: the crate does not renew the parts, and adds no member.
- A `KeyShare` cannot be cloned or printed, and is wiped when it is dropped. To leave no copy when it is made, use [`accept_into`](safety.md).

## Without a dealer

The members can also make the key together, so that nobody ever has it. This is ours too: the RFC leaves it out.

1. They agree on their numbers, on the threshold, and on 32 random bytes for this creation only: `CreationTerms`.
2. Each one draws keys as the dealer does, and publishes their public keys with a proof that it has the first: `CreationTerms::prove_possession`.
3. Each one checks what the others published: `Creation::start`.
4. Each one sends to each other member, in secret, a part of its own keys: `deal_share`.
5. Each one sends to all a hash of what it saw, `Creation::transcript`, by a way that shows who speaks.
6. With all of this, each one has its part of the key: `Creation::finish_into`.

Nobody uses the key before all have said that they went through the last step. The repository has [the whole creation in code](https://github.com/bitcoin-2050/p521-schnorr-rs/blob/main/docs/frost.md#a-key-without-a-dealer).

FROST has proofs by its authors, for a dealer who is honest. No proof covers this exact format, on this curve.
