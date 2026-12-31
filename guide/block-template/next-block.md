<!-- title: Create a Bitcoin block template on your own chain, in Rust -->
<!-- description: Tell bitcoin2050-block-template what your chain is, its headers and its coins, and get the next Bitcoin block to mine in Rust, with its coinbase and its time. -->
# Build the next block

The builder asks your chain a few questions: the last block, the headers before it, and whether a coin is unspent. Answer them by implementing two traits, `HeaderAncestry` and `TemplateChain`.

**Not checked here:** your chain. The builder believes the coins and the headers that you give. Validate each block before you connect it, with [`validation`](../validation/README.md) for instance.

This chain is kept in memory. It reads 230 blocks of a test network, then asks for the block after them. Their file is in [`examples-check`](https://github.com/bitcoin-2050/docs/tree/main/examples-check), with the others that this guide reads:

```rust
use std::collections::HashMap;
use std::error::Error;

use bitcoin2050_block_template::script_checks::ScriptExecutionCache;
use bitcoin2050_block_template::{
    AssemblerOptions, ChunkSource, MiningChunk, MissingEntry, TemplateBuilder, TemplateChain,
    TemplateRequest,
};
use bitcoin2050_consensus::{
    AncestorHeader, BlockHeight, HeaderAncestry, NetworkParameters, UnixTimeSeconds,
};
use bitcoin2050_primitives::{Block, BlockHash, BlockHeader, ByteReader, OutPoint};
use bitcoin2050_script::SignatureVerifier;
use bitcoin2050_utxo_store::{Coin, is_unspendable};
use bitcoin2050_validation::chain::ChainTip;

struct Chain {
    /// From the first block to the last.
    headers: Vec<BlockHeader>,
    unspent: HashMap<OutPoint, Coin>,
    tip: ChainTip,
}

impl Chain {
    fn starting_at(first_block: BlockHeader) -> Chain {
        let tip = ChainTip { height: 0, block_hash: first_block.block_hash() };
        Chain { headers: vec![first_block], unspent: HashMap::new(), tip }
    }

    /// Adds a block, already validated.
    fn connect(&mut self, block: &Block) -> Result<(), Box<dyn Error>> {
        if block.header.previous_block_hash != self.tip.block_hash {
            return Err("this block does not follow the last one".into());
        }
        let height = self.tip.height + 1;
        for transaction in &block.transactions {
            for input in &transaction.inputs {
                self.unspent.remove(&input.previous_output);
            }
            let txid = transaction.txid();
            for (output_index, output) in (0..).zip(&transaction.outputs) {
                if is_unspendable(&output.script_pubkey) {
                    continue;
                }
                let coin = Coin {
                    height,
                    is_coinbase: transaction.is_coinbase(),
                    amount_sats: u64::try_from(output.value.0)?,
                    script_pubkey: output.script_pubkey.clone(),
                };
                self.unspent.insert(OutPoint { txid, output_index }, coin);
            }
        }
        self.headers.push(block.header);
        self.tip = ChainTip { height, block_hash: block.header.block_hash() };
        Ok(())
    }

    fn header(&self, height: BlockHeight) -> Option<&BlockHeader> {
        self.headers.get(usize::try_from(height.value()).ok()?)
    }
}

impl HeaderAncestry for Chain {
    fn header_at(&self, height: BlockHeight) -> Option<AncestorHeader> {
        self.header(height).map(AncestorHeader::from_header)
    }
}

impl TemplateChain for Chain {
    fn network(&self) -> &'static NetworkParameters {
        &NetworkParameters::REGTEST
    }

    fn tip(&self) -> ChainTip {
        self.tip
    }

    fn version_at(&self, height: BlockHeight) -> Option<i32> {
        self.header(height).map(|header| header.version)
    }

    fn unspent_coin(&self, outpoint: &OutPoint) -> Option<Coin> {
        self.unspent.get(outpoint).cloned()
    }
}

/// No transaction waits.
struct EmptyMempool;

impl ChunkSource for EmptyMempool {
    fn chunks_in_mining_order(&self) -> impl Iterator<Item = Result<MiningChunk, MissingEntry>> {
        std::iter::empty()
    }
}

/// The first block of regtest, which every node of this network knows.
fn first_block() -> Result<BlockHeader, Box<dyn Error>> {
    let root = "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b";
    Ok(BlockHeader {
        version: 1,
        previous_block_hash: BlockHash::default(),
        merkle_root: root.parse()?,
        time: 1_296_688_602,
        bits: 0x207f_ffff,
        nonce: 2,
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    // 230 blocks, each behind its size on four bytes.
    let bytes = std::fs::read("chain-blocks.dat")?;
    let mut reader = ByteReader::new(&bytes);
    let mut chain = Chain::starting_at(first_block()?);
    while reader.unread_byte_count() > 0 {
        let size_bytes = usize::try_from(reader.read_u32_le()?)?;
        chain.connect(&Block::decode_exact(reader.read_bytes(size_bytes)?)?)?;
    }

    let (verifier, scripts) = (SignatureVerifier::new(), ScriptExecutionCache::new());
    let builder = TemplateBuilder::new(&chain, &verifier, &scripts);
    let request = TemplateRequest {
        now: UnixTimeSeconds::new(1_800_000_000), // The clock.
        coinbase_output_script: &[0x51], // Anyone can spend it: put your own script here.
        options: AssemblerOptions::DEFAULT,
    };
    let template = builder.build(&EmptyMempool, &request)?.template;

    assert_eq!(template.height.value(), 231);
    assert_eq!(template.header.previous_block_hash, chain.tip.block_hash);
    assert_eq!(template.coinbase_value.to_string(), "2500000000 sat");
    Ok(())
}
```

To put transactions in it, give a [mempool](waiting-transactions.md) in place of `EmptyMempool`.

## What you ask for

| `AssemblerOptions` | It means | Unless told otherwise |
| --- | --- | --- |
| `max_weight` | the most the block weighs | 4,000,000, what a block can hold |
| `reserved_weight` | the part kept for the header and the coinbase | 8,000 |
| `coinbase_sigops_reserved` | the signature checks kept for the coinbase | 400 |
| `min_fee_rate_sats_per_kilo_vbyte` | the lowest fee rate taken | any that pays |
| `contents` | the transactions, or none | the transactions |

If your coinbase pays many outputs, reserve more: a block above the limit is worth nothing.

## A new block arrives

Every second spent on the old block is lost. With `contents: TemplateContents::CoinbaseOnly`, the builder skips the transactions: send that template to the miners at once, then the full one when it is ready.

A template also gets old without a new block, as better fees come in. When to build again is up to you.
