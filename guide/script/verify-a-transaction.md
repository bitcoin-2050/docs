<!-- title: Verify a Bitcoin transaction in Rust: bitcoin2050-script -->
<!-- description: Verify every input of a Bitcoin transaction in Rust with verify_input: the coins it spends, the shared signature hashes, the rules of the block. -->
# Verify a transaction

This says whether each input of a transaction may spend its coin, by the rules of a block.

**Not checked here:** that the coins exist, that they are unspent, that their amounts are those you give, and that the transaction does not give more than it takes. An input that passes is not a payment you received.

You need the transaction, and the output that each of its inputs spends: its amount and its script. A transaction does not hold them, it only names them. A node finds them in its set of coins.

This one is an example of BIP143. Its first input spends an old output, a public key. Its second one is segwit, and signs the amount too:

```rust
use bitcoin2050_primitives::Transaction;
use bitcoin2050_script::{
    ScriptFlags, SignatureVerifier, SpentOutput, TransactionDigests, verify_input,
};

/// Verifies every input. `spent_outputs` has one for each input, in the same order.
fn verify(
    verifier: &SignatureVerifier,
    transaction: &Transaction,
    spent_outputs: &[SpentOutput],
) -> Result<(), Box<dyn std::error::Error>> {
    // An error if there is not one spent output for each input.
    let digests = TransactionDigests::new(transaction, spent_outputs)?;
    for input_index in 0..transaction.inputs.len() {
        verify_input(verifier, &digests, input_index, ScriptFlags::POST_TAPROOT)?;
    }
    Ok(())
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
        "01000000000102fff7f7881a8099afa6940d42d1e7f6362bec38171ea3edf433541db4e4ad969f000000\
         00494830450221008b9d1dc26ba6a9cb62127b02742fa9d754cd3bebf337f7a55d114c8e5cdd30be0220\
         40529b194ba3f9281a99f2b1c0a19c0489bc22ede944ccf4ecbab4cc618ef3ed01eeffffffef51e1b804\
         cc89d182d279655c3aa89e815b1b309fe287d9b2b55d57b90ec68a0100000000ffffffff02202cb20600\
         0000001976a9148280b37df378db99f66f85c95a783a76ac7a6d5988ac9093510d000000001976a9143b\
         de42dbee7e4dbe6a21b2d50ce2f0167faa815988ac000247304402203609e17b84f6a7d30c80bfa610b5\
         b4542f32a8a0d5447a12fb1366d7f01cc44a0220573a954c4518331561406f90300e8f3358f51928d43c\
         212a8caed02de67eebee0121025476c2e83188368da1ff3e292e7acafcdb3566bb0ad253f62fc70f07ae\
         ee635711000000",
    );
    let transaction = Transaction::decode_exact(&bytes.ok_or("not hexadecimal")?)?;
    let scripts = [
        "2103c9f4836b9a4f77fc0d81f7bcb01b7f1b35916864b9476c241ce9fc198bd25432ac",
        "00141d0f172a0ecb48aee1be1f2687d2963ae33f71a1",
    ];
    let mut spent_outputs = Vec::new();
    for (script, amount_sats) in scripts.into_iter().zip([625_000_000, 600_000_000]) {
        let script_pubkey = from_hex(script).ok_or("not hexadecimal")?;
        spent_outputs.push(SpentOutput { amount_sats, script_pubkey });
    }

    let verifier = SignatureVerifier::new();
    verify(&verifier, &transaction, &spent_outputs)?;
    println!("{}: every input may spend its coin", transaction.txid());

    // An output is missing: an error, not a verdict on the transaction.
    assert!(verify(&verifier, &transaction, &[]).is_err());
    Ok(())
}
```

## The parts

- `SignatureVerifier` holds the tables of the curve. Make one for the whole program.
- `TransactionDigests` holds the hashes that the signatures of a transaction share. Make one per transaction: what its segwit and taproot inputs share is then hashed once, whatever their number.
- `ScriptFlags` are the rules. `POST_TAPROOT` has them all, as every block since taproot. For an older block, [ask for its own](old-blocks.md).

The first two can be shared between threads: see [Verify many inputs](many-inputs.md).

## What is left to you

A transaction whose inputs all pass can still be invalid. The coins must exist, unspent, and the transaction must not give more than it takes. The amounts you give must be the real ones: segwit and taproot sign them, but an older input does not, and nothing here can tell you that its amount is wrong.
