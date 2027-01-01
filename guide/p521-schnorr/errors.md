<!-- title: P-521 Schnorr error codes in C: bad key, bad signature -->
<!-- description: Each status that bitcoin2050-p521-schnorr returns in C, what it means and what to do: lengths, reserved bits, points off the curve, bad batches and tree paths. -->
# Errors

Every function that can fail returns a `p521_schnorr_status`. `P521_SCHNORR_OK` is 0. The values of the refusal go into the `p521_schnorr_error_detail` that you give, or nowhere if you give `NULL`:

```c
#include <stdio.h>
#include <stdlib.h>

#include <p521_schnorr.h>

/* Says why a key is refused: 1 if it is good. */
static int explain_key(const unsigned char *bytes, size_t length) {
    p521_schnorr_public_key public_key;
    p521_schnorr_error_detail detail;
    p521_schnorr_status status =
        p521_schnorr_public_key_parse(&public_key, bytes, length, &detail);
    if (status == P521_SCHNORR_PUBLIC_KEY_WRONG_LENGTH) {
        printf("a key has %d bytes, not %zu\n", P521_SCHNORR_PUBLIC_KEY_BYTES, detail.length_bytes);
    } else if (status != P521_SCHNORR_OK) {
        printf("this is no key: status %d\n", (int)status);
    }
    return status == P521_SCHNORR_OK;
}

int main(void) {
    const unsigned char too_short[3] = {1, 2, 3};
    return explain_key(too_short, sizeof(too_short)) ? EXIT_FAILURE : EXIT_SUCCESS;
}
```

The names below start with `P521_SCHNORR_`.

## A public key

| Status | It means |
| --- | --- |
| `PUBLIC_KEY_WRONG_LENGTH` | it has not 66 bytes: `length_bytes` |
| `PUBLIC_KEY_RESERVED_BITS_SET` | its first byte, `first_byte`, holds a bit that must be zero |
| `PUBLIC_KEY_COORDINATE_NOT_BELOW_PRIME`, `PUBLIC_KEY_NOT_ON_CURVE` | no key has these bytes, or the key was never read |

## A signature

| Status | It means |
| --- | --- |
| `EQUATION_FAILS` | it is well written, and does not sign this message with this key |
| `SIGNATURE_WRONG_LENGTH` | it has not 131 bytes: `length_bytes` |
| `SIGNATURE_RESERVED_BITS_SET`, `NONCE_COORDINATE_NOT_BELOW_PRIME`, `RESPONSE_NOT_BELOW_ORDER`, `NONCE_NOT_ON_CURVE` | no signature has these bytes |

For whoever verifies, all of them mean the same: refuse.

## A secret key

| Status | It means | Do |
| --- | --- | --- |
| `SECRET_KEY_WRONG_LENGTH` | it has not 66 bytes | check what you read |
| `SECRET_KEY_NOT_BELOW_ORDER` | the number is too large | clear the 7 high bits of the first byte, or draw again; with `p521_schnorr_bip.h`, draw again |
| `SECRET_KEY_ZERO` | zero, or a key that was cleared | read it again |
| `SECRET_KEY_WRONG_FIRST_BYTE` | with `p521_schnorr_bip.h`, the format of the draft BIP: the first byte, `first_byte`, is neither `0x10` nor `0x14` | check that the key was made for this format |
| `SIGN_SELF_VERIFICATION_FAILED` | the signature just made was wrong: the machine failed | do not trust this machine with the key |
| `SIGN_MESSAGE_TOO_LONG` | with `p521_schnorr_bip.h`: the message, `length_bytes`, is longer than `P521_SCHNORR_BIP_SIGNED_MESSAGE_MAX_BYTES` | sign its hash |
| `SIGN_NONCE_IS_ZERO` | one chance in 2^521 | it does not happen |
| `COMPUTATION_FAULT`, from any function | a multiplication gave a point that is not on the curve, or a key changed in memory: the processor or the memory failed. Nothing is given out, and no key is made or written | read the key again from where you keep it, then try again; if it comes back, do not use this machine with the key |

## A batch

| Status | It means | Do |
| --- | --- | --- |
| `BATCH_INVALID_SIGNATURE` | the signature at `index` is bad, for the reason in `cause` | refuse that one |
| `BATCH_WEIGHT_SOURCE_FAILED` | your function gave no random bytes | nothing was verified |
| `BATCH_WEIGHT_OUT_OF_RANGE` | it gave zero, or a number too large | look at your source of random bytes |
| `BATCH_EMPTY` | there is nothing to verify | an empty batch is not a good one |
| `BATCH_SCRATCH_TOO_SMALL`, `BATCH_SCRATCH_MISALIGNED` | the scratch space is not what was asked | take the size from `p521_schnorr_batch_scratch_bytes`, and the space from `malloc` |

## Signing together

When a member is at fault, `index` is their place in the group.

| Status | It means | Do |
| --- | --- | --- |
| `MUSIG_SHARE_INVALID`, `MUSIG_SHARE_NOT_BELOW_ORDER` | the share of the member at `index` is bad | ask them again, and start with new nonces |
| `MUSIG_PUBLIC_NONCE_RESERVED_BITS_SET`, `MUSIG_PUBLIC_NONCE_COORDINATE_NOT_BELOW_PRIME`, `MUSIG_PUBLIC_NONCE_NOT_ON_CURVE` | the public nonce of the member at `index` is bad | the same |
| `MUSIG_DUPLICATE_PUBLIC_NONCE`, `MUSIG_NONCES_CANCEL` | a member copied the nonce of another, or chose theirs after seeing the others | somebody is not playing fair |
| `MUSIG_NONCE_ALREADY_USED` | this nonce signed, or was cleared | draw another one: a nonce signs once |
| `MUSIG_NONCE_OF_ANOTHER_KEY`, `MUSIG_NONCE_OF_ANOTHER_GROUP`, `MUSIG_NONCE_OF_ANOTHER_MESSAGE`, `MUSIG_NONCE_NOT_IN_THE_SESSION` | the nonce was made for something else | your program mixed two signatures: start again |
| `MUSIG_FRESH_BYTES_ARE_ZERO` | nobody filled the random bytes, or they served already | draw them from the system |
| `MUSIG_NOT_A_MEMBER` | the key that signs is not in the group | check the keys |
| `MUSIG_TOO_FEW_MEMBERS`, `MUSIG_DUPLICATE_KEY` | a group has two keys at least, all different | check the keys |
| `MUSIG_WRONG_COUNT`, `MUSIG_NO_SUCH_MEMBER` | not one nonce or one share for each member | count them |
| `MUSIG_NOT_READY` | a group or a session that was refused | look at the answer before |
| `MUSIG_KEYS_CANCEL` | one chance in 2^521 | it does not happen |

## Signing by some of the members

When a signer is at fault, `index` is their place in the list of the signers. In a creation, it is the place of the member.

| Status | It means | Do |
| --- | --- | --- |
| `FROST_SHARE_INVALID`, `FROST_SHARE_NOT_BELOW_ORDER` | the share of the signer at `index` is bad | start again without them, and with new nonces |
| `FROST_PUBLIC_NONCE_RESERVED_BITS_SET`, `FROST_PUBLIC_NONCE_COORDINATE_NOT_BELOW_PRIME`, `FROST_PUBLIC_NONCE_NOT_ON_CURVE` | the public nonce of the signer at `index` is bad | the same |
| `FROST_SECRET_SHARE_DOES_NOT_MATCH`, `FROST_SECRET_SHARE_NOT_BELOW_ORDER` | this part of the key is not the one of the commitment | do not use it: the dealer made a mistake, or cheats |
| `FROST_NONCE_ALREADY_USED` | this nonce signed, or was cleared | draw another one: a nonce signs once |
| `FROST_NONCE_OF_ANOTHER_SHARE`, `FROST_NONCE_NOT_IN_THE_SESSION`, `FROST_SHARE_OF_ANOTHER_GROUP`, `FROST_NOT_A_SIGNER` | the nonce or the part of the key belongs to something else | your program mixed two signatures: start again |
| `FROST_FRESH_BYTES_ARE_BAD` | the random bytes are not: a half of zeroes, or two equal halves | draw them from the system |
| `FROST_NOT_ENOUGH_SIGNERS` | fewer signers than the threshold | wait for the others |
| `FROST_SIGNERS_OUT_OF_ORDER`, `FROST_IDENTIFIER_ZERO` | the signers go from the lowest number up, and none is zero | sort the list |
| `FROST_WRONG_COUNT`, `FROST_NO_SUCH_SIGNER` | not one share for each signer | count them |
| `FROST_BAD_THRESHOLD`, `FROST_BAD_MEMBER_COUNT`, `FROST_NO_SUCH_MEMBER` | a threshold is from 2 to 65,535, and there are as many members at least | check the numbers |
| `FROST_NOT_READY` | a group, a part or a session that was refused | look at the answer before |
| `FROST_POSSESSION_NOT_PROVED`, `FROST_DEALT_SHARE_DOES_NOT_MATCH` | in a creation, the member at `index` published or sent something false | there is no key: start again without them |
| `FROST_TRANSCRIPTS_DIFFER` | the member at `index` did not see the same contributions | somebody told two stories: start again |
| `FROST_CONTRIBUTIONS_CANCEL` | the contributions of a creation cancel each other | with honest members, it does not happen: do not use this key |
| `FROST_NONCES_CANCEL`, `FROST_SECRET_SHARE_IS_ZERO` | one chance in 2^521 | it does not happen |

## Signatures locked to a secret

| Status | It means |
| --- | --- |
| `PRESIGNATURE_EQUATION_FAILS` | this pre-signature is not for this message, this key and this point |
| `PRESIGNATURE_WRONG_LENGTH` | it has not 132 bytes |
| `PRESIGNATURE_RESERVED_BITS_SET`, `PRESIGNATURE_COORDINATE_NOT_BELOW_PRIME`, `PRESIGNATURE_RESPONSE_NOT_BELOW_ORDER`, `PRESIGNATURE_NOT_ON_CURVE` | no pre-signature has these bytes |
| `PRESIGNATURE_WITHOUT_A_NONCE` | whoever made it gave their key away: refuse it |
| `PRESIGNATURE_OF_ANOTHER_SIGNATURE`, `ADAPTOR_SECRET_NOT_FOUND` | this signature does not come from this pre-signature: it teaches you nothing |

For whoever receives one, all of them mean the same: do nothing in return.

## The other modules

| Status | It means |
| --- | --- |
| `COMMITMENT_DOES_NOT_MATCH` | the key does not commit to this data |
| `TWEAK_NOT_BELOW_ORDER`, `TWEAK_ZERO`, `TWEAK_CANCELS_THE_KEY` | the number that you add makes no key |
| `SEED_WRONG_LENGTH` | a seed has 32 to 64 bytes |
| `HARDENED_FROM_A_PUBLIC_KEY` | only the secret side has this child: `index` is its place in the path |
| `DERIVATION_TOO_DEEP` | a tree has 255 levels |
| `DERIVED_KEY_IS_ZERO` | one chance in 2^521 |
| `EXTENDED_KEY_WRONG_LENGTH`, `EXTENDED_KEY_UNKNOWN_FORMAT`, `EXTENDED_KEY_WRONG_KIND`, `EXTENDED_KEY_ROOT_WITH_A_PARENT` | these bytes are not the extended key that you ask for |
