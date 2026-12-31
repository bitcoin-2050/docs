<!-- title: Verify Bitcoin inputs on several threads in Rust -->
<!-- description: Verify the inputs of large Bitcoin transactions on several threads in Rust, sharing the signature hashes and lending the coins instead of copying them. -->
# Verify many inputs

A large transaction is judged sooner on several threads, and without a copy of its coins.

**Not checked here:** the coins themselves, and what the transaction does with them. See [Verify a transaction](verify-a-transaction.md).

The inputs of a transaction do not depend on each other: each can be judged on its own thread. The verifier and the digests are shared by reference, and what the segwit and taproot inputs have in common is hashed once, by the first thread that needs it.

```rust
use std::num::NonZeroUsize;
use std::thread;

use bitcoin2050_script::{
    InputError, ScriptFlags, SignatureVerifier, TransactionDigests, verify_input,
};

/// Every input of one transaction, on `thread_count` threads: an error if one of them is invalid.
fn verify_transaction(
    verifier: &SignatureVerifier,
    digests: &TransactionDigests<'_>,
    rules: ScriptFlags,
    thread_count: NonZeroUsize,
) -> Result<(), InputError> {
    let input_count = digests.transaction().inputs.len();
    let verify_share = |first: usize| {
        (first..input_count)
            .step_by(thread_count.get())
            .try_for_each(|input_index| verify_input(verifier, digests, input_index, rules))
    };
    thread::scope(|scope| {
        let workers: Vec<_> = (0..thread_count.get())
            .map(|first| scope.spawn(move || verify_share(first)))
            .collect();
        // Wait for all of them, then look at the verdicts.
        let verdicts: Vec<_> = workers.into_iter().map(|worker| worker.join()).collect();
        verdicts.into_iter().try_for_each(|verdict| match verdict {
            Ok(share) => share,
            Err(panic) => std::panic::resume_unwind(panic),
        })
    })
}
```

For a small transaction, one thread is enough: starting another costs more than it saves.

## Lend the coins

`TransactionDigests::new` takes a slice of `SpentOutput`, which own their scripts. If your coins are already in memory somewhere, lend them: implement `SpentOutputSource`, and nothing is copied.

```rust
use bitcoin2050_primitives::Transaction;
use bitcoin2050_script::sighash::SignatureHashError;
use bitcoin2050_script::{SpentOutputRef, SpentOutputSource, SpentOutputs, TransactionDigests};

/// The coins of a transaction, as your program keeps them.
#[derive(Debug)]
struct FoundCoins {
    amounts_sats: Vec<u64>,
    scripts: Vec<Box<[u8]>>,
}

impl SpentOutputSource for FoundCoins {
    fn output_count(&self) -> usize {
        self.scripts.len()
    }

    fn output_at(&self, input_index: usize) -> Option<SpentOutputRef<'_>> {
        Some(SpentOutputRef {
            amount_sats: *self.amounts_sats.get(input_index)?,
            script_pubkey: self.scripts.get(input_index)?,
        })
    }
}

fn digests_of<'spend>(
    transaction: &'spend Transaction,
    coins: &'spend FoundCoins,
) -> Result<TransactionDigests<'spend>, SignatureHashError> {
    TransactionDigests::with_spent(transaction, SpentOutputs::from_source(coins))
}
```

## Know which way an input took

`verify_input` tries a direct way first, and runs the scripts when there is none (see [How it works](how-it-works.md)). `verify_common_form` is the direct way alone. It says which form it found, and what it cost, so that you can measure:

```rust
use bitcoin2050_script::{
    Coverage, InputError, ScriptFlags, SignatureVerifier, TransactionDigests, verify_common_form,
};

fn describe(
    verifier: &SignatureVerifier,
    digests: &TransactionDigests<'_>,
    input_index: usize,
) -> Result<String, InputError> {
    let verdict = verify_common_form(verifier, digests, input_index, ScriptFlags::POST_TAPROOT)?;
    Ok(match verdict.coverage {
        Coverage::Verified(form) => {
            let checks = verdict.work.ecdsa_verifications + verdict.work.schnorr_verifications;
            format!("valid, as {form:?}, with {checks} signatures checked")
        }
        Coverage::NotCovered => "not decided: its scripts must run".to_owned(),
    })
}
```

`Coverage::NotCovered` never means valid. Only `verify_input` and `verify_input_with_flags` decide.
