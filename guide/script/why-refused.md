<!-- title: Why is a Bitcoin input invalid? Read the script error in Rust -->
<!-- description: Read the exact script error of a refused Bitcoin input in Rust, with the names every node and every test vector uses, such as EVAL_FALSE. -->
# Know why an input is refused

The first payment ever made with Bitcoin is signed. Take one satoshi from it, and the signature is no longer that of the transaction:

```rust
use bitcoin2050_primitives::Transaction;
use bitcoin2050_script::{
    InputError, ScriptFlags, SignatureVerifier, SpentOutput, TransactionDigests, verify_input,
};

/// "valid", or the name of the rule that the first input breaks.
fn verdict(
    transaction: &Transaction,
    spent_outputs: &[SpentOutput],
) -> Result<&'static str, Box<dyn std::error::Error>> {
    let digests = TransactionDigests::new(transaction, spent_outputs)?;
    match verify_input(&SignatureVerifier::new(), &digests, 0, ScriptFlags::POST_TAPROOT) {
        Ok(()) => Ok("valid"),
        // The input is judged, and refused.
        Err(InputError::Script(error)) => Ok(error.name()),
        // The transaction has no such input: nothing was judged.
        Err(error) => Err(error.into()),
    }
}

/// The bytes that `text` writes in hexadecimal; `None` if it does not.
fn from_hex(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u32> = text.chars().map(|digit| digit.to_digit(16)).collect::<Option<_>>()?;
    let bytes = digits.chunks(2).map(|pair| match pair {
        [high, low] => u8::try_from(high * 16 + low).ok(),
        _ => None,
    });
    bytes.collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = from_hex(
        "0100000001c997a5e56e104102fa209c6a852dd90660a20b2d9c352423edce25857fcd3704000000004847\
         304402204e45e16932b8af514961a1d3a1a25fdf3f4f7732e9d624c6c61548ab5fb8cd410220181522ec8e\
         ca07de4860a4acdd12909d831cc56cbbac4622082221a8768d1d0901ffffffff0200ca9a3b000000004341\
         04ae1a62fe09c5f51b13905f07f06b99a2f7159b2225f374cd378d71302fa28414e7aab37397f554a7df5f\
         142c21c1b7303b8a0626f1baded5c72a704f7e6cd84cac00286bee0000000043410411db93e1dcdb8a016b\
         49840f8c53bc1eb68a382e97b1482ecad7b148a6909a5cb2e0eaddfb84ccf9744464f82e160bfa9b8b64f9\
         d4c03f999b8643f656b412a3ac00000000",
    );
    let mut transaction = Transaction::decode_exact(&bytes.ok_or("not hexadecimal")?)?;
    let script = from_hex(
        "410411db93e1dcdb8a016b49840f8c53bc1eb68a382e97b1482ecad7b148a6909a5cb2e0eaddfb84ccf974\
         4464f82e160bfa9b8b64f9d4c03f999b8643f656b412a3ac",
    );
    let script_pubkey = script.ok_or("not hexadecimal")?;
    let spent_outputs = [SpentOutput { amount_sats: 5_000_000_000, script_pubkey }];
    assert_eq!(verdict(&transaction, &spent_outputs)?, "valid");

    for output in &mut transaction.outputs {
        output.value.0 -= 1;
    }
    // The script ran, and ended with false on the stack.
    assert_eq!(verdict(&transaction, &spent_outputs)?, "EVAL_FALSE");
    Ok(())
}
```

## Two kinds of errors

`InputError::Script` is a verdict: the input is invalid under the rules you gave. If they are those of a block, so is that block. `InputError::InputIndexOutOfRange` and `InputError::SpentOutputCount` are mistakes in your program: the transaction has no such input, or its coins are not all there. Do not treat them as a verdict.

## The names

`ScriptError::name` gives the name that the test vectors of the network use, and `ScriptError` is an enum, so you can also match on it. The first rule broken decides. The rules are checked in the same order as nodes check them, so that you find the same name as they do.

A bad signature often gives `EVAL_FALSE`, as here: `OP_CHECKSIG` puts false on the stack, and the script goes on. It is the end of the script that fails.

`error.explanation()` gives a sentence for the person whose transaction is refused. [Errors](errors.md) explains every name.
