<!-- title: Build and encode a Bitcoin transaction in Rust -->
<!-- description: Build or change a Bitcoin transaction in Rust, encode it with or without its witnesses, and compute its size and weight without a buffer. -->
# Write a transaction

This makes a transaction, encodes it as nodes send it to each other, and gives its size.

**The fee is what the outputs leave of the inputs, and nothing stops you from leaving too much.** Forget the output that brings the change back, and all the rest of the coin goes to the miner. This crate does not know what the coin is worth: compute the fee yourself, as below, and look at it before you sign.

The fields of `Transaction` and `Block` are public. Build one, or change one, and encode it:

```rust
use bitcoin2050_primitives::address::{AddressError, AddressPrefixes, decode_destination};
use bitcoin2050_primitives::{
    OutPoint, SerializedAmount, Transaction, TransactionEncoding, TransactionInput,
    TransactionOutput, Txid, Witness,
};

/// A transaction that spends `coin` and gives each address its satoshis. It is not signed yet.
fn unsigned_transaction(
    coin: OutPoint,
    payments: &[(&str, i64)],
) -> Result<Transaction, AddressError> {
    let mut outputs = Vec::new();
    for (address, amount_sats) in payments {
        let destination = decode_destination(address, &AddressPrefixes::MAINNET)?;
        outputs.push(TransactionOutput {
            value: SerializedAmount(*amount_sats),
            script_pubkey: destination.script_pubkey().into(),
        });
    }
    let input = TransactionInput {
        previous_output: coin,
        script_sig: Vec::new(),
        sequence: 0xffff_fffd,
        witness: Witness::default(),
    };
    Ok(Transaction { version: 2, inputs: vec![input], outputs, lock_time: 0 })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let txid: Txid = "f4184fc596403b9d638783cf57adfe4c75c605f6356fbc91338530e9831e9e16".parse()?;
    let coin = OutPoint { txid, output_index: 0 };
    let coin_sats = 1_000_000;
    let (amount_sats, fee_sats) = (50_000, 500);
    // The change: what is left of the coin comes back to you.
    let change_sats = coin_sats - amount_sats - fee_sats;
    assert!(change_sats > 0);

    let their_address = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
    let my_address = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
    let transaction = unsigned_transaction(
        coin,
        &[(their_address, amount_sats), (my_address, change_sats)],
    )?;
    let paid_sats: i64 = transaction.outputs.iter().map(|output| output.value.0).sum();
    assert_eq!(coin_sats - paid_sats, fee_sats);

    let bytes = transaction.encode(TransactionEncoding::WithWitness);
    assert_eq!(Transaction::decode_exact(&bytes)?, transaction);
    println!("{} bytes, txid {}", bytes.len(), transaction.txid());
    Ok(())
}
```

To sign it, see [Know what to sign](../script/what-to-sign.md).

## With or without the witnesses

`TransactionEncoding::WithWitness` is what nodes send each other. When no input has a witness, it is the old format, byte for byte. `WithoutWitness` is always the old format: its hash is the txid.

## The size

`encoded_size_bytes` counts without encoding. The weight of a transaction, by which miners judge its fee, is three times its size without witnesses plus its whole size:

```rust
use bitcoin2050_primitives::{Transaction, TransactionEncoding, weight_units_from_sizes};

fn weight_units(transaction: &Transaction) -> u64 {
    let base = transaction.encoded_size_bytes(TransactionEncoding::WithoutWitness);
    let total = transaction.encoded_size_bytes(TransactionEncoding::WithWitness);
    weight_units_from_sizes(base, total)
}
```

A block has `weight_units` itself.

## What does not come back

Bytes that decoded always encode back to themselves. The other way has two holes, which are those of the format:

- a transaction with outputs and no input at all is written, but its first bytes then read as the mark of a segwit transaction;
- a script longer than 32 MiB is written, then refused when it is read.

No valid transaction is in either case.
