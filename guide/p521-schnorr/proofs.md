<!-- title: P-521 verification in C: its Rocq proof, function by function -->
<!-- description: What the Rocq proof of p521_schnorr_verify says, the C functions of the P-521 library it goes through, its assumptions, and the tests that cover the rest. -->
# Proofs

The verification of a signature has a proof checked by a machine. For a key that `p521_schnorr_public_key_parse` read, `p521_schnorr_verify` answers `P521_SCHNORR_OK` exactly when draft 6 accepts the signature. This holds for every key, every message, and any bytes given as a signature.

The proof also says that the function touches no memory but its own and what you gave it, and does nothing that C leaves undefined.

## Function by function

The proof goes through every function that `p521_schnorr_verify` calls. These have a theorem of their own, and so do some that only signing calls:

| Functions | What their proofs say |
| --- | --- |
| `p521_uint128_set`, `p521_uint128_add_word`, `p521_uint128_add`, `p521_uint128_add_product`, `p521_uint128_shift_right`, `p521_uint128_low_word` | the arithmetic on 128 bits, in the version made of two words of 64 |
| `p521_copy_words`, `p521_mask_from_bit`, `p521_mask_if_zero`, `p521_mask_is_yes`, `p521_select_word`, `p521_select_words`, `p521_zero_words`, `p521_limbs_from_bytes`, `p521_bytes_from_limbs`, `p521_copy_bytes`, `p521_zero_bytes` | words copied, zeroed and read from bytes; masks and choices made without a branch |
| `p521_take_limb`, `p521_field_store_sums`, `p521_field_add`, `p521_field_mul`, `p521_field_copy`, `p521_field_sub`, `p521_field_negate`, `p521_field_double`, `p521_field_mul_small`, `p521_field_square_inlined`, `p521_field_square`, `p521_field_square_repeatedly`, `p521_double_run`, `p521_field_ripple_carry`, `p521_field_turn_prime_into_zero`, `p521_field_canonical_limbs`, `p521_field_is_zero`, `p521_field_is_odd`, `p521_field_equals`, `p521_field_select`, `p521_field_negate_if`, `p521_field_sqrt`, `p521_field_invert`, `p521_field_to_bytes`, `p521_is_below_prime`, `p521_field_from_bytes` | the arithmetic modulo 2^521 - 1, wherever the result is written: the sum, the difference, the product, the square, the power p - 2 that is the inverse, a square root, the only form below p, the questions, the 66 bytes read and written |
| `p521_affine_copy`, `p521_jacobian_copy`, `p521_affine_generator`, `p521_jacobian_infinity`, `p521_affine_negate`, `p521_jacobian_negate`, `p521_affine_to_jacobian`, `p521_curve_right_side`, `p521_affine_is_on_curve`, `p521_affine_from_x_and_parity`, `p521_jacobian_is_infinity`, `p521_jacobian_equals_affine`, `p521_jacobian_equals`, `p521_jacobian_double`, `p521_bring_to_common_denominator`, `p521_finish_addition`, `p521_jacobian_add_affine_unchecked`, `p521_jacobian_add_unchecked`, `p521_jacobian_add_checked`, `p521_jacobian_add_affine_checked` | the sum, the double and the questions on the points of the curve, infinity and equal points included |
| `p521_rotate_left`, `p521_keccak_theta`, `p521_keccak_rho_pi`, `p521_keccak_chi`, `p521_keccak_permute`, `p521_keccak_xor_byte`, `p521_keccak_byte`, `p521_shake256_init`, `p521_shake256_absorb`, `p521_shake256_squeeze` | SHAKE256 as FIPS 202 defines it, for any bytes and any length |
| `p521_absorb_length`, `p521_absorb_field`, `p521_start_hash`, `p521_hash_fields_of_profile`, `p521_hash_fields` | the hashes of the draft |
| `p521_encode_point`, `p521_decode_coordinate`, `p521_decode_point`, `p521_split_signature`, `p521_join_signature` | a point is read exactly when its 66 bytes encode one, otherwise the first reason to refuse them; a signature cut in two and joined again |
| `p521_subtract_limbs`, `p521_is_below_order`, `p521_scalar_from_bytes`, `p521_scalar_copy`, `p521_scalar_to_bytes`, `p521_scalar_zero_mask`, `p521_scalar_is_zero`, `p521_scalar_odd_mask`, `p521_scalar_select`, `p521_subtract_order_once`, `p521_scalar_add`, `p521_scalar_negate`, `p521_carry_wide_columns`, `p521_bits_from_521`, `p521_fold_at_bit_521`, `p521_scalar_reduce_wide`, `p521_scalar_from_bytes_reduced`, `p521_scalar_mul` | the numbers modulo n: s read, and refused when it is n or more; the sum, the opposite, the product, the reduction |
| `p521_public_number_from_bytes`, `p521_public_number_word`, `p521_public_number_bits`, `p521_public_number_slice`, `p521_wnaf_digits` | the numbers that the product reads, and their signed digits |
| `p521_running_double`, `p521_running_add`, `p521_running_add_affine`, `p521_odd_multiple_index`, `p521_odd_multiples`, `p521_plan_chunk`, `p521_plan_init`, `p521_chunk_table`, `p521_plan_add_chunk_term`, `p521_running_add_multiple`, `p521_plan_run`, `p521_generator_minus_point` | s G - e P, from the 520 points that the source holds |
| `p521_challenge`, `p521_public_key_set`, `p521_decode_parts`, `p521_read_wire`, `p521_decode_signature`, `p521_public_key_point`, `p521_equation_holds`, `p521_verify_parts`, `p521_verify_wire` | the challenge, R and s read from the signature, the equation s G = R + e P, and a key written from its point |
| `p521_start_detail`, `p521_public_key_zero`, `p521_public_key_status`, `p521_schnorr_public_key_parse`, `p521_schnorr_public_key_serialize`, `p521_schnorr_verify` | the key read from bytes of any length, written back, and the verification, whole |
| `doubled`, `uncheckedSum`, `uncheckedSumWithAffine`, `checkedSum`, `oppositeY`, `isAffinePoint`, `isSamePoint`, `isOnCurve`, `generatorX`, `generatorY`, `yOfParity`, `pointEncoding`, `pointAnswer`, `noncePointBytes`, `responseBytes`, `joinedBytes`, `areTables`, `digitsOf`, `generatorMinusPoint`, `isPoint`, `shake`, `hashOfDraft`, `challengeOf`, `accepts` | the formulas that Lean exports, which Rocq proves to be those that the C is proved against |

## Assumptions

The proofs rest on these:

- **The checker**: the small program at the heart of Rocq, and six usual axioms of logic.
- **The statement**: it must say what draft 6 says. It is written in Lean, and short, so read it.
- **One statement for both languages**: for the points, the bytes, the product, the hash and the verdict, Rocq reads what Lean exports, and a proof says that the C is proved against the same functions. You trust the tools that carry it across.
- **The field**: for the arithmetic modulo 2^521 - 1, the statement of the C is a Rocq text written line for line from the Lean one. No machine compares these few lines.
- **The compiler**: the proof reads the C as CompCert understands it, and you compile with Clang or GCC.
- **The arithmetic on 128 bits**: with Clang and GCC, the library uses the 128-bit numbers of the compiler in place of the version that is proved. A test compares the two.
- **Two functions read through `volatile`**: `p521_hide_from_optimiser` gives back its argument, and `p521_wipe` writes zeroes. The proof assumes it.
- **The start of the program**: a proof says that the source writes the constants of the curve, of SHAKE256 and of the draft, and the 520 points of the tables. You trust that the program finds them in memory.
- **That the loops end**: each one counts up to a limit. This is read, not proved.

## The rest is tested

- Signing and the making of keys.
- The batch, and the modules `tweak`, `derivation`, `musig2`, `adaptor`, `frost` and `bip`.
- The wiping of secrets, and the time.

No proof here speaks of the machine code, and none says that nobody can forge a signature. A large quantum computer can.

The proofs, and the program that checks them all again from nothing, are in [p521-schnorr-proofs](https://github.com/bitcoin-2050/p521-schnorr-proofs). The [version in Rust](../p521-schnorr-rs/proofs.md) has proofs of its own.
