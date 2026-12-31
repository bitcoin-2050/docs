<!-- title: See who a Bitcoin transaction pays, in Rust -->
<!-- description: List the amounts and the addresses a Bitcoin transaction pays, in Rust, and see which outputs have no address, such as OP_RETURN. -->
# See who a transaction pays

An output holds an amount and a script. For the usual scripts there is an address, and the other way round:

```rust
use bitcoin2050_primitives::address::{AddressPrefixes, Destination, encode_destination};
use bitcoin2050_primitives::{Block, Transaction};

fn print_payments(transaction: &Transaction) {
    println!("transaction {}", transaction.txid());
    for output in &transaction.outputs {
        let satoshis = output.value.0;
        match Destination::of_script(&output.script_pubkey) {
            Some(destination) => {
                let address = encode_destination(&destination, &AddressPrefixes::MAINNET);
                println!("  {satoshis} satoshis to {address}");
            }
            None => println!("  {satoshis} satoshis to a script that has no address"),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let block = Block::decode_exact(&std::fs::read("block.raw")?)?;
    block.transactions.iter().for_each(print_payments);
    Ok(())
}
```

## The outputs without an address

A public key alone (the way of 2009), a multisig alone, an `OP_RETURN` and anything unusual have none. `of_script` then says `None`. The money is not lost for that, but in an `OP_RETURN`, which nobody can spend: only the short text is missing.

## The amounts

They are in satoshis, a hundred million to the bitcoin. `value` is what the bytes say, as a signed number: nothing has checked that it is between zero and 21 million bitcoins. `constants::MAX_MONEY_SATS` is the limit.

## Who pays

An input does not say its amount, nor its address. It names an output of an earlier transaction, in `previous_output`: find that transaction, and look at its output. The first transaction of a block spends nothing: `is_coinbase` tells it.
