<!-- title: Read Bitcoin node VARINT and compressed scripts in Rust -->
<!-- description: Decode the variable-length integers and the six short script forms that Bitcoin nodes use in their coins database, undo files and snapshots, in Rust. -->
# Read the files of a node

Nodes keep their coins in an encoding of their own, with another way to write a number and six short forms of scripts. The amounts are compressed as [here](numbers-and-amounts.md).

```rust
use bitcoin2050_compact_encoding::{encode_var_int, read_var_int};
use bitcoin2050_primitives::ByteReader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The height of a coin and whether a coinbase made it, in one number.
    let code = 840_000 * 2 + 1;
    let encoded = encode_var_int(code);

    let mut reader = ByteReader::new(encoded.as_bytes());
    let read = read_var_int(&mut reader, u64::from(u32::MAX))?;
    assert_eq!((read / 2, read % 2), (840_000, 1));
    Ok(())
}
```

The second argument of `read_var_int` is the largest number the field can hold. A larger one is refused.

## The scripts

With the option `node-scripts`:

- `write_node_script` writes a script as a node does;
- `node_script_form_of` says which of the six forms it has, if any;
- `append_node_script` gives the script back from the form and its bytes.

An old output that pays an uncompressed key is kept by half of it. Finding the other half is a computation on the curve, hence the option and libsecp256k1.

## Whole files

You rarely need this page. To read a snapshot of the coins take [`snapshot`](../snapshot/README.md), and for the undo data of a block [`swiftsync`](../swiftsync/undo-records.md): both are built on this crate.
