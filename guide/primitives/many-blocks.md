<!-- title: Parse thousands of Bitcoin blocks fast in Rust, without copies -->
<!-- description: Go through thousands of Bitcoin blocks fast in Rust: BlockView reads the scripts in place, and hashes the txids from the bytes received. -->
# Read a lot of blocks

`Block` copies every script out of the bytes. `BlockView` copies nothing: it reads the scripts where they are. That is what you want to go through the whole chain.

```rust
use bitcoin2050_primitives::{BlockView, DecodeError};

/// The number of inputs of a block, and the bytes of all its output scripts.
fn count(bytes: &[u8]) -> Result<(usize, usize), DecodeError> {
    let block = BlockView::decode_exact(bytes)?;
    let mut input_count = 0;
    let mut script_bytes = 0;
    for transaction in &block.transactions {
        input_count += transaction.inputs().len();
        for output in transaction.outputs() {
            script_bytes += output.script_pubkey().len();
        }
    }
    Ok((input_count, script_bytes))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (input_count, script_bytes) = count(&std::fs::read("block.raw")?)?;
    println!("{input_count} inputs, {script_bytes} bytes of output scripts");
    Ok(())
}
```

A view lives as long as the bytes it reads. To keep a transaction, take `to_owned_transaction`, and for a block `to_owned_block`.

## The three forms of a block

| Type | Take it when |
| --- | --- |
| `BlockView` | you read, and the bytes stay in memory |
| `Block` | you keep it, or change it |
| `IdentifiedBlock` | you keep it, and need every txid |

## The txids

A view hashes the bytes received, so it does not have to encode a transaction again to know its txid. Ask for the whole block at once:

```rust
use bitcoin2050_primitives::{BlockView, DecodeError};

fn print_txids(bytes: &[u8]) -> Result<(), DecodeError> {
    for identifiers in BlockView::decode_exact(bytes)?.transaction_identifiers() {
        println!("{} {}", identifiers.txid, identifiers.wtxid);
    }
    Ok(())
}
```

`Block::decode_exact_with_identifiers` gives an owned block with them, hashed on the way. Hashing is most of the work of reading a block: when you need the txids twice, keep them.
