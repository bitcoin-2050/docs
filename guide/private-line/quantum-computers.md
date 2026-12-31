<!-- title: Encryption made to resist quantum computers, in Rust -->
<!-- description: What an encrypted call of private-line rests on: ML-KEM-768 mixed with X25519 for its secret, SHRINCS for the signatures, what a listener could open one day. -->
# Quantum computers

Somebody can record a call today, and wait for a quantum computer to open it. A call is made to resist that.

## The secret of a call

It comes out of two calculations, mixed together:

- **ML-KEM-768** (FIPS 203), the standard of NIST for this. Nobody knows today how a quantum computer would break it.
- **X25519**, an elliptic curve. A quantum computer large enough would break it.

To open a call that was recorded, somebody must break both, or take the secrets from one of the two computers during the call. The code of ML-KEM comes from the crate `ml-kem`. It is young: that is why X25519 stands beside it.

| Somebody, one day | What they get |
| --- | --- |
| breaks X25519 with a quantum computer | nothing of what is said, nor who calls: ML-KEM still stands in front of them |
| breaks ML-KEM | the same: X25519 still stands in front of them |
| breaks both | what was said in the calls that they recorded, and the place of either end |

What is said is sealed with AES-256-GCM or ChaCha20-Poly1305.

## Who is at the other end

The keys of the day are signed with [SHRINCS](../shrincs-rs/README.md) (BIP 363). These signatures rest on SHA-256 alone, and nobody knows how a quantum computer would forge one.

If somebody forged them one day, they could take a place from then on, and would not open the calls of before.

BIP 363 is still a draft. If a later version of it changes the keys, the two ends of your calls must take that version together, and make new keys.

## What stays in the open

A quantum computer sees no more of a call than anybody who listens today: that there is one, between which addresses, when, and how many bytes each message has. [The whole list is here](safety.md#seen-by-whoever-listens).

## Your own programs

A call protects what is on the line. What you write on a disk, or send in another way, needs its own protection. And whoever breaks into one of the two computers reads what this computer reads: no encryption changes that.
