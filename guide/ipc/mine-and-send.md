<!-- title: Build a coinbase and submit a mined block to a node, in Rust -->
<!-- description: Make a coinbase from a node's template in Rust, link it to the header with the Merkle path, search a nonce, and submit the solution over the Unix socket. -->
# Mine it and send it

The node gives everything but the coinbase, which is yours. Build it, compute the Merkle root, search a nonce, send what you found:

**Not checked here:** the node. A miner works for whoever gives it templates: connect only to a node of yours. And if the script that you pay is not really yours, the reward is lost.

```rust
use std::error::Error;

use bitcoin2050_consensus::{NetworkParameters, check_proof_of_work};
use bitcoin2050_ipc::node_client::{BlockTemplateClient, CoinbaseFields, Solution};
use bitcoin2050_primitives::{
    BlockHeader, ByteReader, Hash256, MerkleRoot, OutPoint, SerializedAmount, Transaction,
    TransactionEncoding, TransactionInput, TransactionOutput, Witness,
};

/// A coinbase that pays everything to `script`. Another `extra_nonce` gives another block to try.
fn coinbase(
    fields: &CoinbaseFields,
    script: &[u8],
    extra_nonce: u64,
) -> Result<Transaction, Box<dyn Error>> {
    // The node's prefix holds the height. After it: a push of eight bytes.
    let mut script_sig = fields.script_sig_prefix.clone();
    script_sig.push(8);
    script_sig.extend_from_slice(&extra_nonce.to_le_bytes());

    let mut outputs = vec![TransactionOutput {
        value: SerializedAmount(fields.block_reward_remaining_sats),
        script_pubkey: script.into(),
    }];
    // The commitment to the witnesses is one of them: without it, the block is refused.
    for bytes in &fields.required_outputs {
        let mut reader = ByteReader::new(bytes);
        let value = SerializedAmount(reader.read_i64_le()?);
        let script_pubkey = reader.read_length_prefixed_bytes()?.into();
        reader.expect_end()?;
        outputs.push(TransactionOutput { value, script_pubkey });
    }
    let input = TransactionInput {
        previous_output: OutPoint::NULL,
        script_sig,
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

/// The root of the block, from its coinbase and the hashes beside it.
fn merkle_root(coinbase: &Transaction, path: &[Vec<u8>]) -> Result<MerkleRoot, Box<dyn Error>> {
    let mut hash = *coinbase.txid().as_hash().as_bytes();
    for beside in path {
        if beside.len() != hash.len() {
            return Err("a hash of the path has not 32 bytes".into());
        }
        hash = *Hash256::double_sha256(&[hash.as_slice(), beside].concat()).as_bytes();
    }
    Ok(MerkleRoot::from_hash(Hash256::from_bytes(hash)))
}

/// Searches a nonce, and sends the block. `false` if no nonce gives a hash low enough: try again
/// with another extra nonce.
fn mine_and_send(
    template: &BlockTemplateClient,
    network: &NetworkParameters,
    script: &[u8],
    extra_nonce: u64,
) -> Result<bool, Box<dyn Error>> {
    let coinbase = coinbase(&template.get_coinbase_tx()?, script, extra_nonce)?;
    let mut header =
        BlockHeader::decode(&mut ByteReader::new(&template.get_block_header()?))?;
    header.merkle_root = merkle_root(&coinbase, &template.get_coinbase_merkle_path()?)?;

    let found = (0..=u32::MAX).find(|nonce| {
        header.nonce = *nonce;
        check_proof_of_work(&header, network).is_ok()
    });
    let Some(nonce) = found else {
        return Ok(false);
    };
    let verdict = template.submit_solution(&Solution {
        version: header.version.cast_unsigned(),
        timestamp: header.time,
        nonce,
        coinbase: &coinbase.encode(TransactionEncoding::WithWitness),
    })?;
    if verdict.result {
        return Ok(true);
    }
    Err(format!("the node refused the block: {} {}", verdict.reason, verdict.debug).into())
}
```

This loop finds a block on regtest at once. On the main network, machines made for it do the search: give them the header and the target, and keep the coinbase to send with what they find.

- **Send the coinbase with its witness.** The node puts it in place of its own.
- **Read `verdict.result`.** An answer without an error is not yet a block accepted. `reason` is the word that nodes use, such as `high-hash`.
- **Keep the template** until the answer came. The solution is only worth something for the template it was found on.

## A block made elsewhere

`MiningClient::check_block` judges a whole block without connecting it: all its rules, or all but the proof of work and the Merkle root, with `CheckOptions`. Pools use it to check a proposal. `submit_block` sends a whole block.
