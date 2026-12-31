// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

use std::collections::{HashMap, HashSet};

use bitcoin2050_block_template::graph::TransactionGraph;
use bitcoin2050_block_template::script_checks::ScriptExecutionCache;
use bitcoin2050_block_template::{
    AssemblerOptions, TemplateBuilder, TemplateChain, TemplateError, TemplateRequest, ValidityError,
};
use bitcoin2050_consensus::{BlockHeight, NetworkParameters, UnixTimeSeconds};
use bitcoin2050_mempool_cluster::FeeAndWeight;
use bitcoin2050_primitives::{
    Block, BlockHeader, ByteReader, Hash256, OutPoint, SerializedAmount, Transaction,
    TransactionEncoding, TransactionInput, TransactionOutput, Txid, Witness,
};
use bitcoin2050_script::SignatureVerifier;
use bitcoin2050_utxo_store::Coin;

use super::judge;
use crate::damage::{changes, cuts, file};
use crate::template::waiting::departures::leaving;
use crate::template::waiting::departures::mining::json::answer;
use crate::template::waiting::departures::mining::json::fallback::always_a_template;
use crate::template::waiting::departures::mining::{mine, paying};
use crate::template::waiting::{Mempool, check_locks};
use crate::template::{Chain, EmptyMempool, first_block};

const OP_TRUE: u8 = 0x51;

fn blocks() -> Vec<Block> {
    let bytes = file("chain-blocks.dat");
    let mut reader = ByteReader::new(&bytes);
    let mut blocks = Vec::new();
    while reader.unread_byte_count() > 0 {
        let size_bytes = usize::try_from(reader.read_u32_le().unwrap()).unwrap();
        let block = Block::decode_exact(reader.read_bytes(size_bytes).unwrap());
        blocks.push(block.unwrap());
    }
    blocks
}

/// The chain without its last block, and that block: its transactions are what waits.
fn chain_and_next_block() -> (Chain, Block) {
    let mut blocks = blocks();
    let next = blocks.pop().unwrap();
    let mut chain = Chain::starting_at(first_block().unwrap());
    for block in &blocks {
        chain.connect(block).unwrap();
    }
    (chain, next)
}

fn waiting_in(block: &Block) -> Vec<Vec<u8>> {
    let others = block.transactions.iter().skip(1);
    others
        .map(|each| each.encode(TransactionEncoding::WithWitness))
        .collect()
}

/// A minute after the last block.
fn clock(chain: &Chain) -> UnixTimeSeconds {
    let last: &BlockHeader = chain.headers.last().unwrap();
    UnixTimeSeconds::new(i64::from(last.time) + 60)
}

fn request(chain: &Chain) -> TemplateRequest<'static> {
    TemplateRequest {
        now: clock(chain),
        coinbase_output_script: &[OP_TRUE],
        options: AssemblerOptions::DEFAULT,
    }
}

fn filled(chain: &Chain, verifier: &SignatureVerifier, block: &Block) -> Mempool {
    let mut mempool = Mempool::default();
    for bytes in waiting_in(block) {
        mempool.accept(chain, verifier, &bytes).unwrap();
    }
    mempool
}

#[test]
fn passing_what_waits_is_mined_then_leaves() {
    let (mut chain, next) = chain_and_next_block();
    let verifier = SignatureVerifier::new();
    let mut mempool = filled(&chain, &verifier, &next);
    let waiting_count = next.transactions.len() - 1;
    assert!(waiting_count > 0);

    let now = clock(&chain);
    let builder = TemplateBuilder::new(&chain, &verifier, &mempool.scripts);
    let built = builder.build(&mempool, &request(&chain)).unwrap();
    assert_eq!(built.template.transactions.len(), waiting_count);
    assert_eq!(
        (built.scripts.run, built.scripts.from_cache),
        (0, waiting_count)
    );
    // The block that was really mined claimed the same.
    let claimed = next.transactions[0].outputs[0].value.0;
    assert_eq!(
        built.template.coinbase_value.value(),
        claimed.unsigned_abs()
    );

    let template = paying(&builder, &built.template, &[OP_TRUE], 7, now).unwrap();
    let mined = mine(&template, &NetworkParameters::REGTEST).unwrap();
    chain.connect(&mined).unwrap();
    let gone = leaving(&mined, &mempool.graph, &mempool.spent_by);
    assert_eq!(gone.len(), waiting_count);
    mempool
        .graph
        .remove_transactions(&Vec::from_iter(gone))
        .unwrap();
    assert_eq!(mempool.graph.transaction_count(), 0);
}

#[test]
fn breaking_a_changed_or_cut_transaction_never_enters() {
    let (chain, next) = chain_and_next_block();
    let verifier = SignatureVerifier::new();
    let first = waiting_in(&next).swap_remove(0);
    let mut mempool = Mempool::default();
    let bad = changes(&first, 1).chain(cuts(&first, 1).map(<[u8]>::to_vec));
    for bytes in bad {
        assert!(mempool.accept(&chain, &verifier, &bytes).is_err());
    }
    assert_eq!(mempool.graph.transaction_count(), 0);
    assert!(mempool.entries.is_empty() && mempool.spent_by.is_empty());
    assert!(mempool.scripts.is_empty());
    // The good one still enters, once.
    mempool.accept(&chain, &verifier, &first).unwrap();
    assert!(mempool.accept(&chain, &verifier, &first).is_err());
    assert_eq!(mempool.graph.transaction_count(), 1);
}

#[test]
fn breaking_a_coinbase_and_a_confirmed_transaction_never_enter() {
    let (mut chain, next) = chain_and_next_block();
    let verifier = SignatureVerifier::new();
    let coinbase = next.transactions[0].encode(TransactionEncoding::WithWitness);
    assert!(
        Mempool::default()
            .accept(&chain, &verifier, &coinbase)
            .is_err()
    );
    chain.connect(&next).unwrap();
    for bytes in waiting_in(&next) {
        assert!(
            Mempool::default()
                .accept(&chain, &verifier, &bytes)
                .is_err()
        );
    }
}

/// "The builder believes the coins": here, one that the mempool relied on is gone.
#[test]
fn breaking_one_bad_transaction_leaves_an_empty_block_to_mine() {
    let (mut chain, next) = chain_and_next_block();
    let verifier = SignatureVerifier::new();
    let mempool = filled(&chain, &verifier, &next);
    let taken = next.transactions[1].inputs[0].previous_output;
    chain.unspent.remove(&taken).unwrap();

    let builder = TemplateBuilder::new(&chain, &verifier, &mempool.scripts);
    let refusal = builder.build(&mempool, &request(&chain)).unwrap_err();
    assert!(matches!(
        refusal,
        TemplateError::Invalid(ValidityError::MissingInput { .. })
    ));
    let built = always_a_template(&builder, &mempool, &request(&chain)).unwrap();
    assert!(built.template.transactions.is_empty());
}

#[test]
fn breaking_a_coinbase_that_claims_one_satoshi_more_is_refused() {
    let (chain, _) = chain_and_next_block();
    let (verifier, scripts) = (SignatureVerifier::new(), ScriptExecutionCache::new());
    let builder = TemplateBuilder::new(&chain, &verifier, &scripts);
    let mut template = builder
        .build(&EmptyMempool, &request(&chain))
        .unwrap()
        .template;
    template.coinbase.outputs[0].value.0 += 1;
    let refusal = paying(&builder, &template, &[OP_TRUE], 0, clock(&chain)).unwrap_err();
    assert!(matches!(
        refusal.downcast_ref(),
        Some(ValidityError::CoinbaseAmount { .. })
    ));
}

#[test]
fn breaking_a_block_that_does_not_follow_changes_nothing() {
    let (mut chain, _) = chain_and_next_block();
    let (tip, coin_count) = (chain.tip, chain.unspent.len());
    assert!(chain.connect(&blocks()[3]).is_err());
    assert_eq!((chain.tip, chain.unspent.len()), (tip, coin_count));
}

fn spending(outpoint: OutPoint, sequence: u32) -> Transaction {
    Transaction {
        version: 2,
        inputs: vec![TransactionInput {
            previous_output: outpoint,
            script_sig: vec![],
            sequence,
            witness: Witness::default(),
        }],
        outputs: vec![TransactionOutput {
            value: SerializedAmount(1),
            script_pubkey: vec![OP_TRUE].into(),
        }],
        lock_time: 0,
    }
}

fn txid(number: u8) -> Txid {
    Txid::from_hash(Hash256::from_bytes([number; 32]))
}

/// Another transaction takes the coin of a waiting one: what depends on it leaves too.
#[test]
fn breaking_a_conflict_takes_all_its_descendants_away() {
    let pays = FeeAndWeight::transaction(100, 400).unwrap();
    let mut graph = TransactionGraph::new();
    let (parent, child, grandchild, stranger) = (txid(1), txid(2), txid(3), txid(4));
    graph.add_transaction(parent, pays, &[]).unwrap();
    graph.add_transaction(child, pays, &[parent]).unwrap();
    graph.add_transaction(grandchild, pays, &[child]).unwrap();
    graph.add_transaction(stranger, pays, &[]).unwrap();
    let coin = OutPoint {
        txid: txid(9),
        output_index: 0,
    };
    let spent_by = HashMap::from([(coin, parent)]);

    let block = Block {
        header: first_block().unwrap(),
        transactions: vec![spending(coin, 0)],
    };
    let gone = leaving(&block, &graph, &spent_by);
    assert_eq!(gone, HashSet::from([parent, child, grandchild]));
}

#[test]
fn breaking_a_relative_lock_still_closed_is_refused() {
    let (chain, _) = chain_and_next_block();
    let height = chain.tip().height + 1;
    let coin = Coin {
        height: height - 5,
        is_coinbase: false,
        amount_sats: 1,
        script_pubkey: vec![OP_TRUE].into(),
    };
    let outpoint = OutPoint {
        txid: txid(9),
        output_index: 0,
    };
    let after = |blocks: u32| {
        let transaction = spending(outpoint, blocks);
        check_locks(&chain, &transaction, std::slice::from_ref(&coin), height)
    };
    assert!(after(5).is_ok());
    assert!(after(6).is_err());
}

#[test]
fn breaking_a_client_that_does_not_know_segwit_gets_nothing() {
    let (chain, next) = chain_and_next_block();
    let verifier = SignatureVerifier::new();
    let mempool = filled(&chain, &verifier, &next);
    let builder = TemplateBuilder::new(&chain, &verifier, &mempool.scripts);
    let template = builder.build(&mempool, &request(&chain)).unwrap().template;

    assert_eq!(answer(&chain, &template, &[], 1), Ok(None));
    let json = answer(&chain, &template, &["segwit"], 1).unwrap().unwrap();
    let json = String::from_utf8(json).unwrap();
    let height = BlockHeight::new(chain.tip().height + 1).value();
    assert!(json.contains(&format!("\"height\":{height}")), "{json}");
    assert!(json.contains(&next.transactions[1].txid().to_string()));
}

/// The block that was really mined after this chain, as if somebody proposed it.
#[test]
fn passing_a_block_that_was_mined_is_a_good_proposal() {
    let (chain, next) = chain_and_next_block();
    let (verifier, scripts) = (SignatureVerifier::new(), ScriptExecutionCache::new());
    let builder = TemplateBuilder::new(&chain, &verifier, &scripts);
    let now = clock(&chain);
    let mut proposal = next.encode(TransactionEncoding::WithWitness);
    assert_eq!(judge(&builder, &proposal, now), Ok(()));
    // Its nonce is not looked at: there is no work yet.
    proposal[79] ^= 1;
    assert_eq!(judge(&builder, &proposal, now), Ok(()));
}

#[test]
fn breaking_a_proposal_with_a_changed_or_missing_byte_is_refused() {
    const HEADER_BYTES: usize = 80;
    let (chain, next) = chain_and_next_block();
    let (verifier, scripts) = (SignatureVerifier::new(), ScriptExecutionCache::new());
    let builder = TemplateBuilder::new(&chain, &verifier, &scripts);
    let now = clock(&chain);
    let proposal = next.encode(TransactionEncoding::WithWitness);
    for changed in changes(&proposal, 1).skip(HEADER_BYTES) {
        assert!(judge(&builder, &changed, now).is_err());
    }
    for cut in cuts(&proposal, 1) {
        assert!(judge(&builder, cut, now).is_err());
    }
}

#[test]
fn breaking_a_proposal_that_claims_too_much_or_comes_too_late_is_named() {
    let (mut chain, mut next) = chain_and_next_block();
    let (verifier, scripts) = (SignatureVerifier::new(), ScriptExecutionCache::new());
    let now = clock(&chain);
    let encoded = next.encode(TransactionEncoding::WithWitness);
    next.transactions[0].outputs[0].value.0 += 1;
    next.header.merkle_root = next.compute_merkle_root().root();
    let greedy = next.encode(TransactionEncoding::WithWitness);
    {
        let builder = TemplateBuilder::new(&chain, &verifier, &scripts);
        let refusal = judge(&builder, &greedy, now).unwrap_err();
        assert_eq!(refusal, "bad-cb-amount");
    }

    // The block of somebody else arrives first.
    chain
        .connect(&Block::decode_exact(&encoded).unwrap())
        .unwrap();
    let builder = TemplateBuilder::new(&chain, &verifier, &scripts);
    let refusal = judge(&builder, &encoded, now).unwrap_err();
    assert_eq!(refusal, "inconclusive-not-best-prevblk");
}

/// "It also refuses a template that says something false of itself."
#[test]
fn breaking_a_template_that_lies_about_itself_is_refused() {
    let (chain, next) = chain_and_next_block();
    let verifier = SignatureVerifier::new();
    let mempool = filled(&chain, &verifier, &next);
    let builder = TemplateBuilder::new(&chain, &verifier, &mempool.scripts);
    let good = builder.build(&mempool, &request(&chain)).unwrap().template;
    let now = clock(&chain);

    let mut lower = good.clone();
    lower.height = BlockHeight::new(100);
    assert!(builder.check(&lower, now).is_err());

    let mut lighter = good.clone();
    let mut entry = (*lighter.transactions[0]).clone();
    entry.weight = bitcoin2050_block_template::units::WeightUnits::ZERO;
    lighter.transactions[0] = std::sync::Arc::new(entry);
    let refusal = builder.check(&lighter, now).unwrap_err();
    assert!(matches!(refusal, ValidityError::WrongEntry { .. }));
    assert_eq!(refusal.reject_reason(), None);
    assert!(builder.check(&good, now).is_ok());
}

/// Neither is signed: they are refused before their scripts are looked at.
#[test]
fn breaking_a_transaction_too_heavy_or_that_pays_too_little_is_refused_first() {
    let (chain, _) = chain_and_next_block();
    let verifier = SignatureVerifier::new();
    let mature = |coin: &Coin| !coin.is_coinbase || chain.tip().height + 1 >= coin.height + 100;
    let (outpoint, coin) = chain.unspent.iter().find(|(_, coin)| mature(coin)).unwrap();
    let refusal_of = |transaction: &Transaction| {
        let bytes = transaction.encode(TransactionEncoding::WithWitness);
        let outcome = Mempool::default().accept(&chain, &verifier, &bytes);
        outcome.unwrap_err().to_string()
    };

    let mut transaction = spending(*outpoint, u32::MAX);
    transaction.outputs[0].value.0 = i64::try_from(coin.amount_sats).unwrap();
    assert_eq!(refusal_of(&transaction), "it pays too little");
    transaction.outputs[0].script_pubkey = vec![OP_TRUE; 100_000].into();
    assert_eq!(refusal_of(&transaction), "it is too heavy");
}
