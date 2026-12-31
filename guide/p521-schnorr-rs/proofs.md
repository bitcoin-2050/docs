<!-- title: P-521 verification in Rust: its Lean proof, function by function -->
<!-- description: What the Lean proof of the P-521 verification in Rust says, the functions it goes through, its assumptions, and the tests that cover the rest. -->
# Proofs

The verification of a signature has a proof checked by a machine. `PublicKey::from_bytes` then `PublicKey::verify` accept exactly the signatures that draft 6 accepts. This holds for any bytes given as a key, every message, and any bytes given as a signature.

It always gives an answer: no panic, no overflow, no index out of bounds. A refusal gives its first cause.

## Function by function

The proof goes through every function that the verification calls. These have a theorem of their own, with the facts that the statement rests on:

| Functions | What their proofs say |
| --- | --- |
| `FieldElement::add`, `FieldElement::sub`, `FieldElement::negate`, `FieldElement::double`, `FieldElement::mul_small`, `FieldElement::mul`, `FieldElement::square`, `FieldElement::square_repeatedly`, `FieldElement::invert`, `FieldElement::canonical_limbs`, `FieldElement::is_zero`, `FieldElement::is_odd`, `FieldElement::equals`, `FieldElement::select`, `FieldElement::negate_if`, `FieldElement::sqrt`, `FieldElement::ZERO`, `FieldElement::from_small`, `FieldElement::ONE`, `FieldElement::from_tight_limbs`, `FieldElement::limbs`, `FieldElement::from_bytes`, `FieldElement::to_bytes`, `low_byte` | the arithmetic modulo 2^521 - 1: the sum, the product, the inverse, the square root, the questions, the 66 bytes read and written |
| `theta`, `rho_and_pi`, `chi_and_iota`, `column_parity`, `column_correction`, `corrected_lane`, `moved_lane`, `mixed_lane`, `permute`, `lane_of_bytes`, `Shake256::new`, `Shake256::xor_byte`, `Shake256::absorb_byte`, `Shake256::absorb_lane`, `Shake256::advance`, `Shake256::absorb`, `Shake256::squeeze` | SHAKE256 as FIPS 202 defines it, for any bytes and any length |
| `absorb_length`, `absorb_field`, `start_hash`, `hash_three_fields` | the hashes of the draft |
| `AffinePoint::GENERATOR`, `AffinePoint::is_on_curve`, `AffinePoint::from_coordinates`, `AffinePoint::x_coordinate`, `AffinePoint::y_coordinate`, `AffinePoint::equals`, `AffinePoint::from_x_and_parity`, `AffinePoint::negate`, `AffinePoint::to_jacobian`, `JacobianPoint::INFINITY`, `JacobianPoint::is_infinity`, `JacobianPoint::to_affine`, `JacobianPoint::equals_affine`, `JacobianPoint::equals`, `JacobianPoint::negate`, `JacobianPoint::double`, `JacobianPoint::add_affine_unchecked`, `JacobianPoint::add_unchecked`, `JacobianPoint::add_checked` | the sum, the double and the questions on the points of the curve, infinity and equal points included |
| `encode_point`, `decode_coordinate`, `decode_point`, `SignatureParts::split`, `SignatureParts::join`, `Scalar::from_bytes` | a point, a number or a signature is read exactly when its bytes encode one, otherwise the first cause to refuse them |
| `PublicNumber::from_bytes`, `PublicNumber::bits`, `PublicNumber::slice`, `PublicNumber::wnaf_digits` | the numbers that the product reads, and their signed digits |
| `VERIFICATION_TABLE`, `generator_minus_point` | s G - e P, with the 520 points of the table, each one the multiple of G that it must be |
| `challenge`, `PublicKey::from_bytes`, `read_wire`, `decode_parts`, `verify_parts`, `PublicKey::verify` | the challenge, the key and the signature read, the equation, and the verification, whole |
| `readSignature`, `verifyBytes` | the signature read from bytes of any length, and the verification from the bytes of the key |
| `fieldPrime`, `CurvePoint`, `pointSum`, `oppositePoint`, `pointMultiple`, `PointReading`, `SignatureReading`, `groupOrder`, `basePoint` | the facts that the statement rests on: p and n are prime, the points form the group of the curve, and the readings of the bytes are well made |
| `doubled`, `uncheckedSum`, `uncheckedSumWithAffine`, `checkedSum`, `isSamePoint`, `isAffinePoint`, `oppositeY`, `isOnCurve`, `generatorX`, `generatorY`, `yOfParity`, `pointEncoding`, `pointAnswer`, `noncePointBytes`, `responseBytes`, `joinedBytes`, `areTables`, `digitsOf`, `generatorMinusPoint`, `isPoint`, `shake`, `hashOfDraft`, `challengeOf`, `accepts` | the formulas given to Rocq for the C are those of the statement |

## Assumptions

The proofs rest on these:

- **The checker**: the small program at the heart of Lean, and the three axioms of its logic.
- **The statement**: it must say what draft 6 says. It is short, so read it.
- **The translation**: two tools, Charon and Aeneas, turn the Rust into Lean before the proof. You trust that they keep its meaning.
- **Three functions of the Rust library**, which the translation leaves out, are written again from their documentation: `black_box`, `wrapping_neg` and `unsigned_abs`.
- **The table**: the crate reads its 520 points with `include_bytes!`. You trust that it gives the bytes of the file, and a short program that writes them for Lean.
- **The compiler**: the proof reads the code as one version of the Rust compiler sees it, and you build with another.

## The rest is tested

- Signing and the making of keys.
- The batch, and the modules `tweak`, `derivation`, `musig2`, `adaptor` and `frost`.
- The wiping of secrets, and the time.

No proof here speaks of the machine code, and none says that nobody can forge a signature. A large quantum computer can.

The proofs, and the program that checks them all again from nothing, are in [p521-schnorr-proofs](https://github.com/bitcoin-2050/p521-schnorr-proofs). The [version in C](../p521-schnorr/proofs.md) has proofs of its own.
