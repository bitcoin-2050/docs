<!-- title: SHRINCS verification in C: its Rocq proof, function by function -->
<!-- description: What the proof of shrincs_verify checked by Rocq says, the C functions it goes through, its assumptions, and the tests that cover the rest of the library. -->
# Proofs

The verification of a signature has a proof checked by a machine. With the engine in plain C, `shrincs_verify` answers `SHRINCS_OK` exactly when BIP 363 accepts the signature, with state or without. This holds for every key, every context, every message, and any bytes given as a signature.

The proof also says that the function touches no memory but its own and what you gave it, and does nothing that C leaves undefined. A message longer than the BIP allows, 2^61 - 384 bytes, is refused.

## Function by function

The proof goes through every function that `shrincs_verify` calls, down to SHA-256. These have a theorem of their own:

| Functions | What their proofs say |
| --- | --- |
| `shrincs_compress_block_portable`, `shrincs_compress_two_blocks_portable` | one step of SHA-256, on one block or on two, as FIPS 180-4 defines it |
| `shrincs_stream_init`, `shrincs_stream_resume`, `shrincs_stream_update`, `shrincs_stream_finalize`, `shrincs_sha256_of_parts` | the SHA-256 of a whole message, given in pieces cut anywhere |
| `shrincs_base_2b`, `shrincs_wots_tw_message_to_indexes`, `shrincs_wots_c_constant_sum_indexes` | a hash is cut into the numbers that say how far each chain is opened |
| `shrincs_address_write_wots_c_hash`, `shrincs_address_write_wots_c_public_key`, `shrincs_address_write_wots_c_grind`, `shrincs_address_write_fxmss_tree` | the 22 bytes that tell each hash from the others, in a signature with state |
| `shrincs_address_write_wots_tw_hash`, `shrincs_address_write_wots_tw_public_key`, `shrincs_address_write_xmss_tree`, `shrincs_address_write_fors_tree`, `shrincs_address_write_fors_roots` | the same, in a signature without state |
| `shrincs_tweakable_init`, `shrincs_f_block`, `shrincs_set_chain_step`, `shrincs_chain_value`, `shrincs_hash_blocks`, `shrincs_node_hash`, `shrincs_grind_hash`, `shrincs_compress_values` | the hashes of the BIP under one key |
| `shrincs_encode_leaf_position`, `shrincs_bound_message_init`, `shrincs_stateful_message_digest`, `shrincs_stateless_message_digest`, `shrincs_split_stateless_digest` | the hash of the message, tied to its context and to the key |
| `shrincs_walk_chains`, `shrincs_wots_c_public_key_from_signature`, `shrincs_wots_tw_public_key_in_tree` | the one-time public key that the chains of a signature lead to |
| `shrincs_fxmss_root_from_leaf`, `shrincs_stateful_root_from_signature`, `shrincs_xmss_root_in_tree`, `shrincs_fors_public_key_in_tree`, `shrincs_hypertree_root` | the climb of each tree, up to its root |
| `shrincs_decode_signature`, `shrincs_decode_stateless` | the bytes are cut where the BIP cuts them, and refused when their length is wrong |
| `shrincs_verify` | the verification, whole |

## Assumptions

The proofs rest on these:

- **The checker**: the small program at the heart of Rocq, and six usual axioms of logic.
- **The statement**: it must say what the BIP and FIPS 180-4 say. It is short, so read it.
- **One statement for both languages**: it is written in Lean, and again in Rocq for the C. A proof says that they are the same function. For that, Rocq reads what Lean exports, and you trust the tools that carry it across.
- **The compiler**: the proof reads the C as CompCert understands it, and you compile with Clang or GCC.
- **The start of the program**: a proof says that the source writes the constants of SHA-256 as FIPS 180-4 gives them. You trust that the program finds them in memory.
- **The standard library**: `memcpy`, `memset` and `memcmp` do what the C standard says.
- **The places in memory**: what you give and what you get back do not overlap.
- **That the loops end**: each one counts up to a limit. This is read, not proved.

## The rest is tested

- Signing, making keys, and the state.
- The engines made of the instructions of the processor, against the one that is proved.
- The wiping of secrets, and the time.

No proof about a library can say that you never put an old state back, or that the scheme itself is safe.

The proofs, and the program that checks them all again from nothing, are in [shrincs-proofs](https://github.com/bitcoin-2050/shrincs-proofs). The [version in Rust](../shrincs-rs/proofs.md) has proofs of its own.
