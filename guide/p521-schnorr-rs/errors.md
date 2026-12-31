<!-- title: Errors of the P-521 Schnorr crate in Rust, one by one -->
<!-- description: PublicKeyError, VerificationError, SecretKeyError, SignError, BatchError and the errors of the P-521 modules in Rust: what each one means, and what to do next. -->
# Errors

Each one says what was wrong, with the values:

```rust
use bitcoin2050_p521_schnorr::{PublicKey, PublicKeyError};

fn main() {
    let answer = PublicKey::from_bytes(&[0; 65]);
    assert_eq!(answer, Err(PublicKeyError::WrongLength { length: 65 }));
}
```

| Error | It means | Do |
| --- | --- | --- |
| `VerificationError::EquationFails` | the signature is well written, and does not sign this message with this key | refuse it |
| any other `VerificationError` | no signature has these bytes | refuse it |
| `PublicKeyError` | no key has these bytes | refuse it |
| `SecretKeyError::NotBelowOrder` | the number is too large | clear the 7 high bits of the first byte, or draw again |
| `SecretKeyError::WrongLength`, `Zero` | this is no secret key | check what you read |
| `SelfVerificationFailed`, in any of the errors | the signature or the share just made was wrong, and is not given out: the machine failed | do not trust this machine with the key |
| `SignError::NonceIsZero` | one chance in 2^521 | it does not happen |
| `ComputationFault`, alone when a key is written, or in any of the errors | a multiplication gave a point that is not on the curve, or a key changed in memory: the processor or the memory failed. Nothing is given out, and no key is made or written | read the key again from where you keep it, then try again; if it comes back, do not use this machine with the key |

## A batch: `BatchError`

| Variant | It means | Do |
| --- | --- | --- |
| `InvalidSignature` | the signature at `index` is bad: `error` says why | refuse that one |
| `WeightSourceFailed` | your function gave no random bytes | nothing was verified |
| `WeightOutOfRange` | it gave zero, or a number too large | look at your source of random bytes |
| `Empty` | there is nothing to verify | an empty batch is not a good one |

## Signing together

When a member is at fault, the error gives their place in the group.

| Error | It means | Do |
| --- | --- | --- |
| `CombineError::ShareInvalid`, `ShareNotBelowOrder` | the share of this member is bad | ask them again, and start with new nonces |
| `SessionError::BadPublicNonce` | the public nonce of this member is bad | the same |
| `SessionError::DuplicatePublicNonce`, `NoncesCancel` | a member copied the nonce of another, or chose theirs after seeing the others | somebody is not playing fair |
| `ShareError::NonceAlreadyUsed` | this nonce signed already | draw another one: a nonce signs once |
| any other `ShareError`, but for `SelfVerificationFailed` | the nonce or the key belongs to something else | your program mixed two signatures: start again |
| `NonceError::FreshBytesAreZero` | nobody filled the random bytes, or they served already | draw them from the system |
| `GroupError` | too few keys, one that comes twice, or a number added that makes no key | check the keys |

## Signing by some of the members

When a signer is at fault, the error gives their place in the list of the signers. In a creation, the text names the member by its identifier, which starts at 1, and `index` holds its place, which starts at 0.

| Error | It means | Do |
| --- | --- | --- |
| `CombineError::ShareInvalid`, `ShareNotBelowOrder` | the share of this signer is bad | start again without them, and with new nonces |
| `SessionError::BadPublicNonce` | the public nonce of this signer is bad | the same |
| any other `SessionError` | too few signers, or a list out of order | sort the list, or wait for the others |
| `AcceptError` | this part of the key is not the one of the commitment | do not use it: the dealer made a mistake, or cheats |
| `ShareError::NonceAlreadyUsed` | this nonce signed already | draw another one: a nonce signs once |
| any other `ShareError`, but for `SelfVerificationFailed` | the nonce or the part of the key belongs to something else | your program mixed two signatures: start again |
| `NonceError` | the random bytes are not: a half of zeroes, or two equal halves | draw them from the system |
| `DealError`, `ThresholdError`, `TermsError` | a threshold is from 2 to 65,535, and there are as many members at least | check the numbers |
| `CreationError`, `FinishError` | this member published or sent something false, or did not see the same contributions | there is no key: start again |

## Signatures locked to a secret

| Error | It means |
| --- | --- |
| `PreSignatureError`, or `CompletionError::PreSignature` | this pre-signature is not for this message, this key and this point: do nothing in return |
| `ExtractionError` | this signature does not come from this pre-signature: it teaches you nothing |

## The other modules

| Error | It means |
| --- | --- |
| `TweakError::CommitmentDoesNotMatch` | the key does not commit to this data |
| any other `TweakError` | the number that you add makes no key |
| `DerivationError::SeedWrongLength` | a seed has 32 to 64 bytes |
| `DerivationError::HardenedFromAPublicKey` | only the secret side has this child: `position` is its place in the path |
| `DerivationError::TooDeep` | a tree has 255 levels |
| `DerivationError::KeyIsZero` | one chance in 2^521 |
| `ExtendedKeyError` | these bytes are not the extended key that you ask for |
