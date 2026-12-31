<!-- title: SHRINCS verification in Rust: its Lean proof by function -->
<!-- description: What the proof of verification checked by Lean says, the Rust functions it goes through, its assumptions, and the tests that cover the rest of the crate. -->
# Proofs

The verification of a signature has a proof checked by a machine. In the default build, `verify` accepts exactly the signatures that BIP 363 accepts, with state or without. This holds for every key, every context, every message up to the 2^61 - 384 bytes that the BIP allows, and any bytes given as a signature.

It always gives an answer: no panic, no overflow, no read out of bounds.

The default build has one engine, in plain Rust: that is the one the proof reads. With the feature `arm-sha2`, `x86-sha-ni` or `x86-avx2`, `verify` takes the instructions of the processor when it has them; `verify_with_engine` lets you keep the engine that is proved.

## Function by function

The proof goes through every function that the verification calls, down to SHA-256. These have a theorem of their own:

| Functions | What their proofs say |
| --- | --- |
| `sha256_portable::compress_block`, `sha256_portable::compress_two_blocks` | one step of SHA-256, on one block or on two, as FIPS 180-4 defines it |
| `sha256_stream::Sha256Stream::new`, `sha256_stream::Sha256Stream::resume`, `sha256_stream::Sha256Stream::update`, `sha256_stream::Sha256Stream::finalize` | the SHA-256 of a whole message, given in pieces cut anywhere |
| `indexes::base_2b`, `indexes::wots_tw_message_to_indexes`, `indexes::wots_c_constant_sum_indexes` | a hash is cut into the numbers that say how far each chain is opened |
| `address::Address::wots_c_hash`, `address::Address::wots_c_public_key`, `address::Address::wots_c_grind`, `address::Address::fxmss_tree`, `address::Address::with_chain_index` | the 22 bytes that tell each hash from the others, in a signature with state |
| `address::Address::wots_tw_hash`, `address::Address::wots_tw_public_key`, `address::Address::xmss_tree`, `address::Address::fors_tree`, `address::Address::fors_roots` | the same, in a signature without state |
| `tweakable::TweakableHash::new`, `tweakable::f_block`, `tweakable::set_chain_step`, `tweakable::chain_value`, `tweakable::TweakableHash::hash_blocks`, `tweakable::TweakableHash::node_hash`, `tweakable::TweakableHash::grind_hash`, `tweakable::TweakableHash::compress_values` | the hashes of the BIP under one key |
| `hash_values::hash_value_at`, `hash_values::hash_values`, `hash_values::joined_values` | the values of 16 bytes that a signature holds, one after the other |
| `message_digest::Context::new`, `message_digest::BoundMessage::new`, `message_digest::encode_leaf_position`, `message_digest::stateful_message_digest`, `message_digest::stateless_message_digest`, `message_digest::split_stateless_digest` | the hash of the message, tied to its context and to the key |
| `chains::walk_public_chains`, `wots::wots_c_public_key_from_signature`, `wots::wots_tw_public_key_from_signature` | the one-time public key that the chains of a signature lead to |
| `trees::fxmss_root_from_leaf`, `verify::stateful_root_from_signature`, `trees::xmss_root_from_leaf`, `trees::fors_public_key_from_signature`, `verify::hypertree_root` | the climb of each tree, up to its root |
| `verify::PublicKey::from_bytes`, `signature::decode_signature`, `signature::decode_stateless` | the bytes are cut where the BIP cuts them, and refused when their length is wrong |
| `verify::verify_with_engine`, `verify::verify` | the verification, whole: with the engine you choose, then with the one of the default build |

## Assumptions

The proofs rest on these:

- **The checker**: the small program at the heart of Lean, and the three axioms of its logic.
- **The statement**: it must say what the BIP and FIPS 180-4 say. It is short, so read it. The [version in C](../shrincs/proofs.md) is proved against the same one.
- **The translation**: two tools, Charon and Aeneas, turn the Rust into Lean before the proof. You trust that they keep its meaning.
- **The compiler**: the proof reads the code as one version of the Rust compiler sees it, and you build with another.

## The rest is tested

- Signing, making keys, and the state.
- The engines made of the instructions of the processor, against the one that is proved.
- The wiping of secrets, and the time.

No proof about a library can say that you never put an old state back, or that the scheme itself is safe.

The proofs, and the program that checks them all again from nothing, are in [shrincs-proofs](https://github.com/bitcoin-2050/shrincs-proofs). The [version in C](../shrincs/proofs.md) has proofs of its own.
