<!-- title: How P-521 Schnorr signatures work: format, hashes and tests -->
<!-- description: The 66 bytes of a P-521 key and the 131 of a Schnorr signature, what is hashed, the draft that is followed, and how the C library is compared with others. -->
# How it works

## The signature

It is the scheme of Schnorr, as in Taproot, on a larger curve. The signer draws a secret number `k`, publishes the point `R = kG`, hashes everything into a number `e`, and gives `s = k + ed`. Whoever verifies looks whether `sG = R + eP`.

| | Bytes | What they hold |
| --- | ---: | --- |
| Public key | 66 | the coordinate `x` of the point, and one bit that says which of its two `y` |
| Signature | 131 | the point `R`, then the number `s` |
| Secret key | 66 | a number from 1 to the order of the curve, less one |

The unused bits must be zero. There is one way to write each key and each signature: any other is refused, and the reason says so.

The hash is SHAKE256. Each use has its own label, and the length of each field is hashed too: what is made for one use is never valid for another.

## The draft

The format is the profile `libp521/v6`, the sixth draft of [libp521](https://github.com/Roasbeef/libp521). It came out on 18 December 2026. **Two drafts never accept each other's signatures.** `P521_SCHNORR_DRAFT` says which one your version follows.

[Commitments](commitments.md) and the [signatures by some of the members](threshold.md) are not in the draft: these formats are ours.

## How it is tested

- A second version, in Python, was written from the text of the draft without looking at the C. Both give the same bytes, and refuse the same changed keys and signatures.
- The version in Rust, by the same author, answers the same to millions of requests drawn at random.
- The signatures published with the draft are accepted.
- The tests pass with Clang and with GCC, and under the detectors of bad addresses and of undefined behaviour.
- Two fuzzing programs tried some 600,000 inputs on the verification and 1,200,000 on the modules, under the same detectors, and found nothing. It is a short run.
- The verification of a signature has a [proof](proofs.md) checked by a machine, down to the arithmetic.

All of this was done by the project itself, on 64-bit ARM processors, and the tests on x86-64 too.
