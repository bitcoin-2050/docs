<!-- title: Bitcoin relay policy in Rust: MINIMALDATA, LOW_S, NULLFAIL -->
<!-- description: Apply the policy rules Bitcoin nodes add before they relay a transaction, such as MINIMALDATA or LOW_S, with verify_input_with_flags in Rust. -->
# Apply the rules of relay

This says whether the scripts of a transaction respect what nodes ask before they pass it on.

**Not checked here:** the coins, the amounts, the fee, the size and the kinds of outputs. Nodes look at all of them before they relay a transaction, and these rules are only about its scripts.

A node asks more of a transaction before it passes it on than a block must respect: numbers in their shortest form, signatures with a low S, no opcode kept for later. A transaction that breaks one of these rules is valid, and a miner may put it in a block. But most nodes will not relay it.

Here is a script that wants the number 3. Both answers push it, but one takes two bytes where a single one is enough:

```rust
use bitcoin2050_script::{
    InputScripts, NoTransactionChecker, ScriptError, SignatureVerifier, VerificationFlag,
    VerificationFlags, verify_script,
};

fn run(script_sig: &[u8], flags: VerificationFlags) -> Result<(), ScriptError> {
    let scripts = InputScripts {
        script_sig,
        // OP_3 OP_EQUAL
        script_pubkey: &[0x53, 0x87],
        witness: &[],
    };
    verify_script(&SignatureVerifier::new(), &scripts, flags, &NoTransactionChecker)
}

fn main() {
    let op_3 = [0x53];
    let one_byte_push_of_3 = [0x01, 0x03];

    // In a block, both are fine.
    assert_eq!(run(&op_3, VerificationFlags::NONE), Ok(()));
    assert_eq!(run(&one_byte_push_of_3, VerificationFlags::NONE), Ok(()));

    // To be relayed, the push must be the shortest one.
    let standard = VerificationFlags::STANDARD;
    assert!(standard.contains(VerificationFlag::MinimalData));
    assert_eq!(run(&op_3, standard), Ok(()));
    assert_eq!(run(&one_byte_push_of_3, standard), Err(ScriptError::MinimalData));
}
```

For the input of a real transaction, `verify_input_with_flags` takes the same flags:

```rust
use bitcoin2050_script::{
    InputError, SignatureVerifier, TransactionDigests, VerificationFlags, verify_input_with_flags,
};

/// Do its scripts respect the rules of relay? This alone is no reason to relay it.
fn check_scripts_before_relay(
    verifier: &SignatureVerifier,
    digests: &TransactionDigests<'_>,
) -> Result<(), InputError> {
    for input_index in 0..digests.transaction().inputs.len() {
        verify_input_with_flags(verifier, digests, input_index, VerificationFlags::STANDARD)?;
    }
    Ok(())
}
```

## Two types, on purpose

- `ScriptFlags` are the rules of a block. They hold no rule of relay, so that nothing a node prefers can ever decide whether a block is valid.
- `VerificationFlags` hold both kinds. `VerificationFlag::is_consensus` tells them apart, and `VerificationFlags::from(rules)` gives the flags of the rules of a block, and no more.

`STANDARD` has every flag but `SIGPUSHONLY`, a rule that P2SH has by itself. To make another set, start from one and use `with` and `without`, or give a list to `VerificationFlags::new`. Two combinations are refused, with a `FlagCombinationError`: `WITNESS` without `P2SH`, and `CLEANSTACK` without both.
