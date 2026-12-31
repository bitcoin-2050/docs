<!-- title: SHRINCS errors in Rust: VerifyError, StateError, SignError -->
<!-- description: Each error of the Rust crate bitcoin2050-shrincs, what it means and what to do: a signature refused, a state that is damaged or used up, a key that has changed. -->
# Errors

What each error means, and what to do about it. Each one is a sentence too:

```rust
use bitcoin2050_shrincs::{SignatureDecodeError, VerifyError, verify};

fn main() {
    let answer = verify(b"a message", &[], b"", &[0; 48]);
    assert_eq!(answer, Err(VerifyError::Malformed(SignatureDecodeError::Empty)));
}
```

## Verifying: `VerifyError`

For whoever verifies, all of them mean the same: refuse.

| Variant | It means |
| --- | --- |
| `StatefulRootMismatch`, `StatelessRootMismatch`, `WotsCCounterRejected` | it is well written, and does not sign this message, in this context, with this key |
| `Malformed` | no signature has these bytes: the `SignatureDecodeError` inside says why |
| `PublicKeyLength` | this is not a public key: one has 48 bytes |
| `ContextTooLong`, `MessageTooLong` | a context has 255 bytes at most, and a message 2^61 or so |

## The state: `StateError`

| Variant | It means | Do |
| --- | --- | --- |
| `Corrupt` | the state is damaged | never repair it: sign without a state |
| `AnotherKey` | this state is that of another key | look for the right one, and sign without a state until then |
| `Exhausted` | all the short signatures are used | sign without a state |

## Signing: `SignError`

| Variant | It means | Do |
| --- | --- | --- |
| `ComputationFault` | a signature without a state, computed twice, did not come out the same, or the tree that a `Signer` keeps does not lead to the root of the key: the computation went wrong, or this tree has changed in memory | make the `Signer` again if you have one, then sign again; if it comes back, do not sign on this computer |
| `InconsistentSecretKey` | a root of the key does not match its seed: a byte has changed, or the computation went wrong | do not use this copy of the key |
| `ReservationForAnotherKey` | it was taken from the state of another key | your program mixed two keys |
| `StatefulBudgetSpent` | all the short signatures are used | sign without a state |
| `ContextTooLong` | a context has 255 bytes at most | hash it first |
| `MessageTooLong`, `WotsCGrindExhausted` | it does not happen in practice | |

## The key: `KeyError`

| Variant | It means | Do |
| --- | --- | --- |
| `Inconsistent` | a root of the key does not match its seed: a byte has changed | do not use this copy of the key |
| `SecretKeyLength` | a secret key has 82 bytes | check what you read |
| `InvalidFxmssStructure` | no such shape, or a depth that it does not allow | see [The shape of the key](sign.md#the-shape-of-the-key) |
