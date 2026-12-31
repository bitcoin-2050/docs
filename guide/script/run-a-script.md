<!-- title: Run a Bitcoin script in Rust without a transaction -->
<!-- description: Run a Bitcoin script in Rust without a transaction, or with your own answers for signatures and lock times, using verify_script and SignatureChecker. -->
# Run a script on its own

`verify_script` takes the scripts of an input, and a checker that answers for the transaction. With `NoTransactionChecker` there is no transaction: every signature fails, and so does every lock time that a flag asks to check. Everything else runs.

```rust
use bitcoin2050_script::{
    InputScripts, NoTransactionChecker, ScriptError, SignatureVerifier, VerificationFlags,
    verify_script,
};

fn main() {
    let run = |script_sig: &[u8]| {
        let scripts = InputScripts {
            script_sig,
            // OP_2 OP_ADD OP_5 OP_EQUAL: give me the number that makes five.
            script_pubkey: &[0x52, 0x93, 0x55, 0x87],
            witness: &[],
        };
        let verifier = SignatureVerifier::new();
        verify_script(&verifier, &scripts, VerificationFlags::NONE, &NoTransactionChecker)
    };
    // OP_3, then OP_4.
    assert_eq!(run(&[0x53]), Ok(()));
    assert_eq!(run(&[0x54]), Err(ScriptError::EvalFalse));
}
```

## Answer for the transaction yourself

To study a script that asks for a signature or a lock time, write your own checker. This one says yes to every signature, and is at a height of your choice. The script locks a coin until block 900,000:

```rust
use bitcoin2050_script::{
    InputScripts, ScriptError, SignatureChecker, SignatureVerifier, SignatureVersion,
    TaprootSpendData, VerificationFlag, VerificationFlags, X_ONLY_PUBLIC_KEY_BYTES, verify_script,
};

/// Every signature is good, and the transaction is locked at this height.
struct AtHeight(i64);

impl SignatureChecker for AtHeight {
    fn is_valid_ecdsa_signature(
        &self,
        _signature: &[u8],
        _public_key: &[u8],
        _script_code: &[u8],
        _version: SignatureVersion,
    ) -> bool {
        true
    }

    fn is_lock_time_satisfied(&self, required_lock_time: i64) -> bool {
        required_lock_time <= self.0
    }

    fn is_sequence_satisfied(&self, _required_sequence: i64) -> bool {
        false
    }

    fn check_schnorr_signature(
        &self,
        _signature: &[u8],
        _public_key: &[u8; X_ONLY_PUBLIC_KEY_BYTES],
        _spend: &TaprootSpendData,
    ) -> Result<(), ScriptError> {
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 900000 OP_CHECKLOCKTIMEVERIFY
    let script_pubkey = [0x03, 0xa0, 0xbb, 0x0d, 0xb1];
    let scripts = InputScripts { script_sig: &[], script_pubkey: &script_pubkey, witness: &[] };
    let flags = VerificationFlags::new(&[VerificationFlag::CheckLockTimeVerify])?;
    let verifier = SignatureVerifier::new();

    let too_early = verify_script(&verifier, &scripts, flags, &AtHeight(899_999));
    assert_eq!(too_early, Err(ScriptError::UnsatisfiedLockTime));
    assert_eq!(verify_script(&verifier, &scripts, flags, &AtHeight(900_000)), Ok(()));
    Ok(())
}
```

Such a verdict says something about the script, and nothing about a real spend. For that, the checker is `TransactionSignatureChecker`, and `verify_input` makes it for you.

## The flags matter

`VerificationFlags::NONE` runs the scripts with none of the rules added since the beginning: no P2SH, no segwit, no lock time. `OP_CHECKLOCKTIMEVERIFY` then does nothing at all. Add the flags of what you study, or take those of a block with `VerificationFlags::from`.
