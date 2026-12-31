<!-- title: Mine blocks on regtest in Rust, through a node's Unix socket -->
<!-- description: A whole miner in Rust, a hundred lines long: it takes a block from your Bitcoin node through its socket, finds the nonce, and sends the block back. -->
# A miner for regtest

On regtest, `bitcoin2050-cli -generate` makes blocks for you. This page is for those who write mining software: a small program that does it from outside. It takes a block to mine from the node through its [Unix socket](mine.md#through-the-socket), finds the nonce, and sends the block back. [`ipc`](../ipc/README.md) explains each call.

**Not checked here:** the node. It gives the block, and the miner believes it: connect only to a node of yours. On the real network this program would find nothing, since it tries one nonce after the other on one processor.

## The program

```sh,no_run
cargo new regtest-miner
cd regtest-miner
cargo add bitcoin2050-consensus bitcoin2050-ipc bitcoin2050-primitives
```

Put this in `src/main.rs`:

```rust,no_run
use std::error::Error;
use std::path::Path;

use bitcoin2050_consensus::{NetworkParameters, check_proof_of_work};
use bitcoin2050_ipc::node_client::{
    BlockTemplateClient, CoinbaseFields, CreateOptions, NodeConnection, Solution,
};
use bitcoin2050_primitives::address::{AddressPrefixes, decode_destination};
use bitcoin2050_primitives::{
    BlockHeader, ByteReader, Hash256, MerkleRoot, OutPoint, SerializedAmount, Transaction,
    TransactionEncoding, TransactionInput, TransactionOutput, Witness,
};

/// The coinbase that the node asks for, paid to `script`.
fn coinbase(fields: &CoinbaseFields, script: Vec<u8>) -> Result<Transaction, Box<dyn Error>> {
    let reward = SerializedAmount(fields.block_reward_remaining_sats);
    let mut outputs = vec![TransactionOutput { value: reward, script_pubkey: script.into() }];
    for bytes in &fields.required_outputs {
        let mut reader = ByteReader::new(bytes);
        let value = SerializedAmount(reader.read_i64_le()?);
        let script_pubkey = reader.read_length_prefixed_bytes()?.into();
        outputs.push(TransactionOutput { value, script_pubkey });
    }
    let input = TransactionInput {
        previous_output: OutPoint::NULL,
        // The height, then something of ours: a script of one byte would be too short.
        script_sig: [fields.script_sig_prefix.as_slice(), &[0]].concat(),
        sequence: fields.sequence,
        witness: Witness::from_items(&fields.witness),
    };
    Ok(Transaction {
        version: fields.version.cast_signed(),
        inputs: vec![input],
        outputs,
        lock_time: fields.lock_time,
    })
}

/// Finds a nonce, which takes two tries on average on regtest, and sends the block.
fn mine(template: &BlockTemplateClient, script: Vec<u8>) -> Result<(), Box<dyn Error>> {
    let coinbase = coinbase(&template.get_coinbase_tx()?, script)?;
    let mut root = *coinbase.txid().as_hash().as_bytes();
    for beside in template.get_coinbase_merkle_path()? {
        root = *Hash256::double_sha256(&[root.as_slice(), &beside].concat()).as_bytes();
    }
    let mut header = BlockHeader::decode(&mut ByteReader::new(&template.get_block_header()?))?;
    header.merkle_root = MerkleRoot::from_hash(Hash256::from_bytes(root));
    while check_proof_of_work(&header, &NetworkParameters::REGTEST).is_err() {
        header.nonce = header.nonce.checked_add(1).ok_or("no nonce is left")?;
    }
    let verdict = template.submit_solution(&Solution {
        version: header.version.cast_unsigned(),
        timestamp: header.time,
        nonce: header.nonce,
        coinbase: &coinbase.encode(TransactionEncoding::WithWitness),
    })?;
    if !verdict.result {
        return Err(format!("refused: {} {}", verdict.reason, verdict.debug).into());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [socket, address, count] = arguments.as_slice() else {
        return Err("usage: miner <socket> <address> <blocks>".into());
    };
    let script = decode_destination(address, &AddressPrefixes::REGTEST)?.script_pubkey();
    let node = NodeConnection::connect(Path::new(socket), "miner")?;
    let mining = node.make_mining()?;
    for _ in 0..count.parse::<u32>()? {
        // `false`: a chain this short looks like one that is still downloading.
        let template = mining
            .create_new_block(CreateOptions::default(), Some(false))?
            .ok_or("the node gave no block")?;
        mine(&template, script.clone())?;
    }
    println!("{count} blocks");
    Ok(())
}
```

Install it, so that your shell finds it:

```sh,no_run
cargo install --path .
```

## Mine a few blocks

Start the node with a socket, and give the miner the socket, your address and a number of blocks:

```sh
bitcoin2050d -regtest -ipcbind=unix:$HOME/node.sock
```

```sh
bitcoin2050-cli -regtest createwallet savings
address=$(bitcoin2050-cli -regtest getnewaddress)
regtest-miner $HOME/node.sock $address 5
bitcoin2050-cli -regtest getblockcount
```

```text
{
  "name": "savings"
}
5 blocks
5
```

## When it stops

- `No such file or directory`, `Connection refused`: the node is stopped, or was started without `-ipcbind`.
- `refused:` and a reason: the node does not want the block. Another one may have come first: ask for a new block, as the program does when you start it again.
- An address of the real network, `bc1…`, is refused: this miner is for regtest only.

```sh
regtest-miner $HOME/node.sock bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4 1
```

```text
Error: ...
```
