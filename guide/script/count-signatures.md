<!-- title: Count Bitcoin sigops in Rust: the 80,000 limit of a block -->
<!-- description: Count the signature operations of a Bitcoin transaction in Rust, and what they cost toward the 80,000 limit of a block, without running a script. -->
# Count the signatures

Signatures are the slow part of a block, so a block may only ask for so many: their cost, added up, is 80,000 at most. The count is made without running anything, on the scripts as they are written.

```rust
use bitcoin2050_primitives::Transaction;
use bitcoin2050_script::sigops::{
    MAX_BLOCK_SIGOPS_COST, legacy_sigop_count, transaction_sigop_cost,
};
use bitcoin2050_script::{InputError, ScriptFlags};

/// Whether the signatures of a block cost too much. An error when there is not one script for each
/// input: the count would be too low, and a bad block would look good.
///
/// `spent_scripts[transaction][input]` is the script of the output that this input spends: an
/// empty list for the coinbase.
fn costs_too_much(
    transactions: &[Transaction],
    spent_scripts: &[Vec<Vec<u8>>],
    rules: ScriptFlags,
) -> Result<bool, InputError> {
    let mut total_cost = 0;
    for (position, transaction) in transactions.iter().enumerate() {
        // Without a list for this transaction, its inputs have no script, and that is an error too.
        let scripts = spent_scripts.get(position).map_or(&[][..], Vec::as_slice);
        let legacy_count = legacy_sigop_count(transaction);
        let scripts = scripts.iter().map(Vec::as_slice);
        total_cost += transaction_sigop_cost(transaction, legacy_count, scripts, rules)?;
    }
    Ok(total_cost > MAX_BLOCK_SIGOPS_COST)
}
```

## What each one costs

| Where the operation is | Cost |
| --- | ---: |
| in the scriptSig or in an output of the transaction | 4 |
| in the redeem script of a P2SH input | 4 |
| in a segwit input of version 0 | 1 |
| in a taproot input | 0 |

Taproot has a budget of its own, that `verify_input` applies: each signature takes 50 units, out of the size of the witness plus 50.

A multisig counts for each of its keys, up to 20. In a redeem script or a witness script, the number of keys is read just before the operation, and is 20 if there is none. In the other scripts it is not read, and a multisig always counts for 20: this is `MultisigCounting::Announced` and `MultisigCounting::Largest`.

```rust
use bitcoin2050_script::sigops::{MultisigCounting, script_sigop_count};

fn main() {
    // OP_1 <key> <key> OP_2 OP_CHECKMULTISIG
    let mut script = vec![0x51];
    for key in [[0x02; 33], [0x03; 33]] {
        script.push(33);
        script.extend(key);
    }
    script.extend([0x52, 0xae]);

    assert_eq!(script_sigop_count(&script, MultisigCounting::Announced), 2);
    assert_eq!(script_sigop_count(&script, MultisigCounting::Largest), 20);
}
```

## Good to know

- An operation counts wherever it is, even in a branch that never runs, and even in an output that nobody can spend.
- The count stops, without an error, at a push that is cut by the end of the script. The script fails there anyway when it runs.
