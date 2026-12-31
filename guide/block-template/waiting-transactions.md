<!-- title: Write a small Bitcoin mempool in Rust, ordered for mining -->
<!-- description: Accept a Bitcoin transaction in Rust: its coins, amounts, locks and scripts, then keep it in a graph that always knows which transactions to mine first. -->
# Keep the waiting transactions

`TransactionGraph` keeps every group of transactions that depend on each other in its best order, as they come and go. A template then finds everything ready. A group made on purpose to be costly gets a good order instead, so that nobody can make you wait.

One invalid transaction is enough to get no template. So check each one when it arrives. This mempool does it, on any chain that implements [`TemplateChain`](next-block.md):

**Not checked here:** the kinds of outputs that nodes refuse to relay, such as dust. And there is no limit on the memory: a real mempool drops what pays the least.

```rust
use std::collections::HashMap;
use std::error::Error;
use std::sync::Arc;

use bitcoin2050_block_template::graph::TransactionGraph;
use bitcoin2050_block_template::script_checks::{ScriptExecutionCache, verify_transaction_scripts};
use bitcoin2050_block_template::units::{Sats, SigopCost, WeightUnits};
use bitcoin2050_block_template::{
    ChunkSource, MempoolEntry, MiningChunk, MissingEntry, TemplateChain,
};
use bitcoin2050_consensus::BlockHeight;
use bitcoin2050_primitives::{
    BlockHash, OutPoint, Transaction, TransactionEncoding, Txid, weight_units_from_sizes,
};
use bitcoin2050_script::sigops::{legacy_sigop_count, transaction_sigop_cost};
use bitcoin2050_script::{ScriptFlags, SignatureVerifier, SpentOutput, VerificationFlags};
use bitcoin2050_utxo_store::Coin;
use bitcoin2050_validation::check::{TransactionRole, check_transaction};
use bitcoin2050_validation::verify::{SequenceLocks, SpentCoin, check_amounts};

/// Below this, no script is run: strangers must pay for the work that they ask for.
const LOWEST_SATS_PER_KILO_WEIGHT_UNITS: u64 = 25;
/// The heaviest transaction that nodes relay.
const HEAVIEST_WEIGHT_UNITS: u64 = 400_000;

#[derive(Default)]
struct Mempool {
    graph: TransactionGraph,
    entries: HashMap<Txid, Arc<MempoolEntry>>,
    /// Which waiting transaction spends each of these outputs.
    spent_by: HashMap<OutPoint, Txid>,
    /// The scripts that passed: the template does not run them again.
    scripts: ScriptExecutionCache,
}

impl ChunkSource for Mempool {
    fn chunks_in_mining_order(&self) -> impl Iterator<Item = Result<MiningChunk, MissingEntry>> {
        self.graph.mining_chunks(|txid| self.entries.get(txid).cloned())
    }
}

impl Mempool {
    /// Takes the transaction in `bytes`, if it can be in the next block.
    fn accept(
        &mut self,
        chain: &impl TemplateChain,
        verifier: &SignatureVerifier,
        bytes: &[u8],
    ) -> Result<Txid, Box<dyn Error>> {
        let transaction = Transaction::decode_exact(bytes)?;
        let base_bytes = transaction.encoded_size_bytes(TransactionEncoding::WithoutWitness);
        let weight_units = weight_units_from_sizes(base_bytes, bytes.len());
        if weight_units > HEAVIEST_WEIGHT_UNITS {
            return Err("it is too heavy".into());
        }
        let identifiers = transaction.identifiers();
        let height = chain.tip().height + 1;
        check_transaction(&transaction, &identifiers, height, TransactionRole::Spending)?;

        let mut coins = Vec::new();
        for input in &transaction.inputs {
            let coin = self.coin(chain, &input.previous_output, height);
            coins.push(coin.ok_or("it spends a coin that does not exist, or no longer")?);
        }
        let fee_sats = check_amounts(&transaction, coins.iter().map(SpentCoin::from), height)?;
        if fee_sats * 1_000 < LOWEST_SATS_PER_KILO_WEIGHT_UNITS * weight_units {
            return Err("it pays too little".into());
        }
        check_locks(chain, &transaction, &coins, height)?;

        // More than a block asks: what is kept for a later rule is refused too.
        let spent_outputs: Vec<SpentOutput> = coins.iter().map(spent_output).collect();
        let flags = VerificationFlags::STANDARD;
        verify_transaction_scripts(verifier, &transaction, &spent_outputs, flags)?;

        let network = chain.network().network();
        let rules =
            ScriptFlags::for_block(network, BlockHeight::new(height), &BlockHash::default());
        let spent_scripts = coins.iter().map(|coin| coin.script_pubkey.as_slice());
        let old_sigops = legacy_sigop_count(&transaction);
        let sigop_cost = transaction_sigop_cost(&transaction, old_sigops, spent_scripts, rules)?;

        // The parents that wait too. The graph refuses a group that grows too large.
        let mut parents: Vec<Txid> = Vec::new();
        for input in &transaction.inputs {
            let parent = input.previous_output.txid;
            if self.entries.contains_key(&parent) && !parents.contains(&parent) {
                parents.push(parent);
            }
        }
        let transaction = Arc::new(transaction);
        let entry = MempoolEntry {
            transaction: Arc::clone(&transaction),
            raw_bytes: Arc::new(bytes.to_vec()),
            identifiers,
            fee: Sats::new(fee_sats),
            weight: WeightUnits::new(weight_units),
            sigop_cost: SigopCost::new(sigop_cost),
        };
        // Its size, or its signature checks if they take more of a block.
        self.graph.add_transaction(identifiers.txid, entry.fee_and_weight()?, &parents)?;

        self.scripts.insert(identifiers.wtxid, rules);
        for input in &transaction.inputs {
            self.spent_by.insert(input.previous_output, identifiers.txid);
        }
        self.entries.insert(identifiers.txid, Arc::new(entry));
        Ok(identifiers.txid)
    }

    /// The coin at `outpoint`, in the chain or made by a transaction that waits. `None` if a waiting
    /// transaction spends it already.
    fn coin(
        &self,
        chain: &impl TemplateChain,
        outpoint: &OutPoint,
        next_height: u32,
    ) -> Option<Coin> {
        if self.spent_by.contains_key(outpoint) {
            return None;
        }
        let Some(parent) = self.entries.get(&outpoint.txid) else {
            return chain.unspent_coin(outpoint);
        };
        let position = usize::try_from(outpoint.output_index).ok()?;
        let output = parent.transaction.outputs.get(position)?;
        Some(Coin {
            height: next_height,
            is_coinbase: false,
            amount_sats: u64::try_from(output.value.0).ok()?,
            script_pubkey: output.script_pubkey.clone(),
        })
    }
}

/// Whether each coin is old enough for what the inputs ask (BIP68).
fn check_locks(
    chain: &impl TemplateChain,
    transaction: &Transaction,
    coins: &[Coin],
    height: u32,
) -> Result<(), Box<dyn Error>> {
    let median_time_at = |height| {
        let time = chain.median_time_past_at(BlockHeight::new(height));
        time.map(|time| time.seconds()).ok_or("the chain lacks a header")
    };
    let spent = coins.iter().map(SpentCoin::from);
    let locks = SequenceLocks::for_transaction(transaction, spent, median_time_at)?;
    Ok(locks.check(height, median_time_at(height.saturating_sub(1))?)?)
}

fn spent_output(coin: &Coin) -> SpentOutput {
    SpentOutput { amount_sats: coin.amount_sats, script_pubkey: coin.script_pubkey.to_vec() }
}
```

When you trust whoever gives you the transactions, your own node for instance, `MempoolEntry::from_bytes` makes an entry in one call, from the bytes of the transaction and the outputs that it spends. It runs no script, and does not look for the inputs: the template does both.

Give it to the builder with its scripts: `TemplateBuilder::new(&chain, &verifier, &mempool.scripts)`, then `builder.build(&mempool, &request)`.

**The order matters.** Scripts are what costs the most to check. What is cheap comes first, so that nobody makes your machine work for nothing. The two limits are yours to choose.

**The scripts are judged by the rules of [relay](../script/relay-rules.md)**, stricter than those of a block. A miner who takes what is kept for a later rule, and has not updated the day this rule starts, mines a block that nodes refuse.

A transaction whose lock time has not passed may enter: the template leaves it waiting. Replacing a transaction by one that pays more is not written here: see [Compare two versions](../mempool-cluster/compare.md).

## When a block arrives

What it holds must leave, and so must everything that spends the same coins, with all that depends on it. Otherwise the next template is refused:

```rust
use std::collections::{HashMap, HashSet};

use bitcoin2050_block_template::graph::TransactionGraph;
use bitcoin2050_primitives::{Block, OutPoint, Txid};

/// The transactions that leave when `block` is connected.
fn leaving(
    block: &Block,
    graph: &TransactionGraph,
    spent_by: &HashMap<OutPoint, Txid>,
) -> HashSet<Txid> {
    let mined: HashSet<Txid> = block.transactions.iter().map(|each| each.txid()).collect();
    let mut leaving = HashSet::new();
    let mut to_visit = Vec::new();
    for input in block.transactions.iter().flat_map(|each| &each.inputs) {
        match spent_by.get(&input.previous_output) {
            Some(txid) if mined.contains(txid) => {
                leaving.insert(*txid);
            }
            // Another one took its coin: it can never be mined, nor what spends it.
            Some(txid) => to_visit.push(*txid),
            None => {}
        }
    }
    while let Some(txid) = to_visit.pop() {
        if leaving.insert(txid) {
            to_visit.extend_from_slice(graph.children_of(&txid));
        }
    }
    leaving
}
```

Remove them from the graph with `remove_transactions`, all at once, then from the two maps. What depended on a mined transaction stays, and goes on alone.

**When the chain goes back**, a coin that a waiting transaction spends may be gone, and a lock may be closed again. The simplest answer is the right one: empty the mempool, and accept again the transactions of the undone blocks, then those that waited.
