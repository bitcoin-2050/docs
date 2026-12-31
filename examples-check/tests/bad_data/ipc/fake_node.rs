// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! A node of the test, on the other end of a pair of sockets. Its template is block 230 of the example
//! chain without its coinbase, and it judges what the miner sends by itself.

use std::collections::VecDeque;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};
use std::thread;

use bitcoin2050_consensus::Network;
use bitcoin2050_ipc::node_client::{ConnectStyle, NodeConnection};
use bitcoin2050_ipc::rpc::ExceptionInfo;
use bitcoin2050_ipc::rpc::server::{
    Capability, IncomingCall, ServerSettings, method_not_implemented, serve_connection,
};
use bitcoin2050_ipc::schema::common::block_ref;
use bitcoin2050_ipc::schema::init::{CONSTRUCT, INIT, MAKE_MINING, construct_struct};
use bitcoin2050_ipc::schema::mining::{
    BLOCK_TEMPLATE, CREATE_NEW_BLOCK, DESTROY, GET_BLOCK_HEADER, GET_COINBASE_MERKLE_PATH,
    GET_COINBASE_TX, GET_TX_FEES, MINING, SUBMIT_SOLUTION, WAIT_NEXT, WAIT_TIP_CHANGED,
    coinbase_tx, submit_solution_params,
};
use bitcoin2050_ipc::schema::{InterfaceId, pointer_result, verdict_results};
use bitcoin2050_ipc::wire::{PointerField, StructSize, WireError};
use bitcoin2050_primitives::{
    Block, ByteReader, Hash256, MerkleRoot, Transaction, TransactionEncoding, TransactionOutput,
};
use bitcoin2050_validation::check::{BlockPlace, check_block_at};

use crate::damage::file;

/// Of the last block of the example chain.
const HEIGHT: u32 = 230;

/// What the node wants in the coinbase.
pub(super) struct Coinbase {
    prefix: Vec<u8>,
    witness: Vec<u8>,
    pub(super) reward_sats: i64,
    pub(super) required_outputs: Vec<Vec<u8>>,
    sequence: u32,
    version: u32,
    lock_time: u32,
}

/// Its answers, for a test to change, and the blocks that it took.
pub(super) struct FakeNode {
    pub(super) header: Vec<u8>,
    pub(super) coinbase: Coinbase,
    pub(super) path: Vec<Vec<u8>>,
    pub(super) fees: Vec<i64>,
    pub(super) has_template: bool,
    /// For each `waitNext`: whether it gives a template.
    pub(super) waits: VecDeque<bool>,
    /// For each `waitTipChanged`: the height and the hash it gives.
    pub(super) tips: VecDeque<Option<(i32, Vec<u8>)>>,
    transactions: Vec<Transaction>,
    pub(super) taken: Mutex<Vec<Block>>,
    asked: Mutex<Asked>,
}

/// How many waits were answered.
#[derive(Default)]
struct Asked {
    waits: usize,
    tips: usize,
}

fn block_230() -> Block {
    let bytes = file("chain-blocks.dat");
    let mut reader = ByteReader::new(&bytes);
    let mut last = Vec::new();
    while reader.unread_byte_count() > 0 {
        let size_bytes = usize::try_from(reader.read_u32_le().unwrap()).unwrap();
        last = reader.read_bytes(size_bytes).unwrap().to_vec();
    }
    Block::decode_exact(&last).unwrap()
}

fn encoded(output: &TransactionOutput) -> Vec<u8> {
    let mut bytes = output.value.0.to_le_bytes().to_vec();
    bytes.push(u8::try_from(output.script_pubkey.len()).unwrap());
    bytes.extend_from_slice(&output.script_pubkey);
    bytes
}

/// The hashes beside the first transaction, from the bottom of the tree to its top.
fn path_of_the_first(transactions: &[Transaction]) -> Vec<Vec<u8>> {
    let mut level: Vec<[u8; 32]> = Vec::new();
    for transaction in transactions {
        level.push(*transaction.txid().as_hash().as_bytes());
    }
    let mut path = Vec::new();
    while level.len() > 1 {
        path.push(level[1].to_vec());
        let mut above = Vec::new();
        for pair in level.chunks(2) {
            let (left, right) = (pair[0], pair[pair.len() - 1]);
            above.push(*Hash256::double_sha256(&[left, right].concat()).as_bytes());
        }
        level = above;
    }
    path
}

impl FakeNode {
    fn on_block_230() -> FakeNode {
        let mut block = block_230();
        let coinbase = block.transactions.remove(0);
        let (reward, required) = coinbase.outputs.split_first().unwrap();
        block.header.merkle_root = MerkleRoot::default();
        block.header.nonce = 0;
        let mut with_coinbase = vec![coinbase.clone()];
        with_coinbase.extend_from_slice(&block.transactions);
        FakeNode {
            header: block.header.encode(),
            path: path_of_the_first(&with_coinbase),
            // A push of two bytes: the height.
            coinbase: Coinbase {
                prefix: coinbase.inputs[0].script_sig[..3].to_vec(),
                witness: coinbase.inputs[0].witness.to_items()[0].clone(),
                reward_sats: reward.value.0,
                required_outputs: required.iter().map(encoded).collect(),
                sequence: coinbase.inputs[0].sequence,
                version: coinbase.version.cast_unsigned(),
                lock_time: coinbase.lock_time,
            },
            fees: vec![100; block.transactions.len()],
            has_template: true,
            waits: VecDeque::new(),
            tips: VecDeque::new(),
            transactions: block.transactions,
            taken: Mutex::default(),
            asked: Mutex::default(),
        }
    }

    pub(super) fn good() -> Arc<FakeNode> {
        Arc::new(FakeNode::on_block_230())
    }

    pub(super) fn changed(change: impl FnOnce(&mut FakeNode)) -> Arc<FakeNode> {
        let mut node = FakeNode::on_block_230();
        change(&mut node);
        Arc::new(node)
    }

    /// The reason to refuse the block of `call`, or nothing once it is taken.
    fn judge(&self, call: &IncomingCall<'_>) -> Result<Option<&'static str>, WireError> {
        let params = call.params();
        let bytes = params.pointer(submit_solution_params::COINBASE);
        let Ok(coinbase) = Transaction::decode_exact(bytes.data_or_empty()?) else {
            return Ok(Some("the coinbase does not read"));
        };
        let mut transactions = vec![coinbase];
        transactions.extend_from_slice(&self.transactions);
        let mut block = Block {
            header: block_230().header,
            transactions,
        };
        block.header.version = params.get(submit_solution_params::VERSION).cast_signed();
        block.header.time = params.get(submit_solution_params::TIMESTAMP);
        block.header.nonce = params.get(submit_solution_params::NONCE);
        block.header.merkle_root = block.compute_merkle_root().root();
        let place = BlockPlace::new(Network::Regtest, HEIGHT);
        let bytes = block.encode(TransactionEncoding::WithWitness);
        if let Err(fault) = check_block_at(place, &bytes, None) {
            return Ok(Some(fault.reject_reason().unwrap_or("it does not read")));
        }
        self.taken.lock().unwrap().push(block);
        Ok(None)
    }
}

/// A client of `node`, which is served by a thread of its own until the client leaves.
pub(super) fn connect(node: &Arc<FakeNode>) -> NodeConnection {
    let (client_side, server_side) = UnixStream::pair().unwrap();
    let init = Arc::new(Init(Arc::clone(node)));
    thread::spawn(move || {
        serve_connection(server_side, init, ServerSettings::new("fake-node")).unwrap();
    });
    NodeConnection::over(client_side, "miner", ConnectStyle::Libmultiprocess).unwrap()
}

struct Init(Arc<FakeNode>);
struct Mining(Arc<FakeNode>);
struct Template(Arc<FakeNode>);

fn failed(error: WireError) -> ExceptionInfo {
    ExceptionInfo::failed(error.to_string())
}

fn unknown(call: &IncomingCall<'_>) -> ExceptionInfo {
    let method = call.method();
    ExceptionInfo::unimplemented(method_not_implemented(method.interface, method.ordinal))
}

/// Answers with `object`, or with nothing in its place.
fn give(
    call: &mut IncomingCall<'_>,
    (size, field): (StructSize, PointerField),
    object: Option<Arc<dyn Capability>>,
) -> Result<(), ExceptionInfo> {
    let results = call.results();
    let root = results.init_root(size).map_err(failed)?;
    match object {
        Some(object) => results.set_capability(root, field, object).map_err(failed),
        None => Ok(()),
    }
}

const RESULT: (StructSize, PointerField) = (pointer_result::SIZE, pointer_result::RESULT);

impl Capability for Init {
    fn interface(&self) -> InterfaceId {
        INIT
    }

    fn call(&self, call: &mut IncomingCall<'_>) -> Result<(), ExceptionInfo> {
        if call.method() == CONSTRUCT {
            let threads = call.thread_map();
            let place = (construct_struct::SIZE, construct_struct::THREAD_MAP);
            return give(call, place, Some(threads));
        }
        if call.method() == MAKE_MINING {
            return give(call, RESULT, Some(Arc::new(Mining(Arc::clone(&self.0)))));
        }
        Err(unknown(call))
    }
}

impl Mining {
    fn next_tip(&self, call: &mut IncomingCall<'_>) -> Result<(), ExceptionInfo> {
        let mut asked = self.0.asked.lock().unwrap();
        let tip = self.0.tips.get(asked.tips).cloned();
        asked.tips += 1;
        let tip = tip.ok_or_else(|| ExceptionInfo::failed("no tip is left"))?;
        let results = call.results();
        let write = || -> Result<(), WireError> {
            let root = results.init_root(pointer_result::SIZE)?;
            if let Some((height, hash)) = tip {
                let slot = results.init_struct(root, pointer_result::RESULT, block_ref::SIZE)?;
                results.set(slot, block_ref::HEIGHT, height)?;
                results.set_data(slot, block_ref::HASH, &hash)?;
            }
            Ok(())
        };
        write().map_err(failed)
    }
}

impl Capability for Mining {
    fn interface(&self) -> InterfaceId {
        MINING
    }

    fn call(&self, call: &mut IncomingCall<'_>) -> Result<(), ExceptionInfo> {
        if call.method() == WAIT_TIP_CHANGED {
            return self.next_tip(call);
        }
        if call.method() != CREATE_NEW_BLOCK {
            return Err(unknown(call));
        }
        let template = Template(Arc::clone(&self.0));
        if self.0.has_template {
            return give(call, RESULT, Some(Arc::new(template)));
        }
        give(call, RESULT, None)
    }
}

impl Template {
    fn next(&self, call: &mut IncomingCall<'_>) -> Result<(), ExceptionInfo> {
        let mut asked = self.0.asked.lock().unwrap();
        let is_better = self.0.waits.get(asked.waits).copied();
        asked.waits += 1;
        match is_better {
            Some(true) => give(call, RESULT, Some(Arc::new(Template(Arc::clone(&self.0))))),
            Some(false) => give(call, RESULT, None),
            None => Err(ExceptionInfo::failed("no block is left")),
        }
    }

    fn write_answer(&self, call: &mut IncomingCall<'_>) -> Result<bool, WireError> {
        let (method, node) = (call.method(), &self.0);
        if method == SUBMIT_SOLUTION {
            let reason = node.judge(call)?;
            let results = call.results();
            let root = results.init_root(verdict_results::SIZE)?;
            results.set(root, verdict_results::RESULT, reason.is_none())?;
            results.set_text(root, verdict_results::REASON, reason.unwrap_or_default())?;
            results.set_text(root, verdict_results::DEBUG, "")?;
            return Ok(true);
        }
        let results = call.results();
        let root = results.init_root(pointer_result::SIZE)?;
        if method == GET_BLOCK_HEADER {
            results.set_data(root, pointer_result::RESULT, &node.header)?;
        } else if method == GET_TX_FEES {
            results.set_eight_byte_list(root, pointer_result::RESULT, &node.fees)?;
        } else if method == GET_COINBASE_MERKLE_PATH {
            results.set_data_list(root, pointer_result::RESULT, &node.path)?;
        } else if method == GET_COINBASE_TX {
            let slot = results.init_struct(root, pointer_result::RESULT, coinbase_tx::SIZE)?;
            let coinbase = &node.coinbase;
            results.set(slot, coinbase_tx::VERSION, coinbase.version)?;
            results.set(slot, coinbase_tx::SEQUENCE, coinbase.sequence)?;
            results.set(slot, coinbase_tx::LOCK_TIME, coinbase.lock_time)?;
            let reward = coinbase_tx::BLOCK_REWARD_REMAINING_SATS;
            results.set(slot, reward, coinbase.reward_sats)?;
            results.set_data(slot, coinbase_tx::SCRIPT_SIG_PREFIX, &coinbase.prefix)?;
            results.set_data(slot, coinbase_tx::WITNESS, &coinbase.witness)?;
            let required = coinbase_tx::REQUIRED_OUTPUTS;
            results.set_data_list(slot, required, &coinbase.required_outputs)?;
        } else {
            return Ok(method == DESTROY);
        }
        Ok(true)
    }
}

impl Capability for Template {
    fn interface(&self) -> InterfaceId {
        BLOCK_TEMPLATE
    }

    fn call(&self, call: &mut IncomingCall<'_>) -> Result<(), ExceptionInfo> {
        if call.method() == WAIT_NEXT {
            return self.next(call);
        }
        match self.write_answer(call) {
            Ok(true) => Ok(()),
            Ok(false) => Err(unknown(call)),
            Err(error) => Err(failed(error)),
        }
    }
}
