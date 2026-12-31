// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! What the section `block-files` says of damaged files, shown on the files of its examples.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test code: a failing unwrap or index is the test failure, with its location"
)]

use std::fs;
use std::path::Path;

use bitcoin2050_block_files::{
    BlockDirectory, FileEnd, FileScanOutcome, IndexedBlock, NetworkMagic, UndoReader,
    encode_record, encode_undo_record, order_by_header_links, scan_file,
};
use bitcoin2050_consensus::{NetworkParameters, check_proof_of_work};
use bitcoin2050_primitives::{Block, BlockHeader, ByteReader};
use bitcoin2050_swiftsync::{BlockUndo, encode_block_undo};
use bitcoin2050_utxo_store::Coin;

/// Where the nonce of a header is.
const NONCE_POSITION: usize = 76;

fn directory() -> BlockDirectory {
    BlockDirectory::open(Path::new("blocks"), NetworkMagic::MAINNET).unwrap()
}

/// The three first blocks of the chain in one file, without a mask.
fn file_of_three_blocks(change: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut middle = fs::read("block-1.raw").unwrap();
    change(&mut middle);
    let blocks = [
        fs::read("block-0.raw").unwrap(),
        middle,
        fs::read("block-2.raw").unwrap(),
    ];
    blocks
        .iter()
        .flat_map(|block| encode_record(NetworkMagic::MAINNET, block).unwrap())
        .collect()
}

fn scan(file: &[u8]) -> (Vec<IndexedBlock>, FileEnd) {
    use bitcoin2050_block_files::{BlockFileNumber, ObfuscationKey};
    let scan = scan_file(
        file,
        BlockFileNumber(0),
        ObfuscationKey::NONE,
        NetworkMagic::MAINNET,
    );
    (scan.blocks, scan.end)
}

#[test]
fn passing_the_files_of_the_examples_hold_the_chain_and_a_block_apart() {
    let files: Vec<FileScanOutcome> = directory().scan_all_files();
    let blocks = files
        .into_iter()
        .flat_map(|file| file.scan.blocks)
        .collect();
    let mut lengths: Vec<usize> = order_by_header_links(blocks)
        .segments
        .iter()
        .map(|segment| segment.blocks.len())
        .collect();
    lengths.sort_unstable();
    assert_eq!(lengths, [1, 3]);
}

/// The record of each block in a `rev` file, masked, and the zeros after them.
fn undo_file(blocks: &[(&str, &BlockUndo)], zero_count: usize) -> Vec<u8> {
    let mut file = Vec::new();
    for (block_file, undo) in blocks {
        let block = Block::decode_exact(&fs::read(block_file).unwrap()).unwrap();
        let previous_block_hash = block.header.previous_block_hash;
        let coins = encode_block_undo(undo).unwrap();
        file.extend(
            encode_undo_record(NetworkMagic::MAINNET, &previous_block_hash, &coins).unwrap(),
        );
    }
    directory().key().apply(&mut file, 0);
    file.resize(file.len() + zero_count, 0);
    file
}

/// The two undo files of the examples. Block 170 spends the first coin of block 9, and its last output
/// pays the change to the same key.
fn undo_files() -> [(&'static str, Vec<u8>); 2] {
    let payment = Block::decode_exact(&fs::read("block.raw").unwrap()).unwrap();
    let spent = BlockUndo {
        transactions: vec![vec![Coin {
            height: 9,
            is_coinbase: true,
            amount_sats: 5_000_000_000,
            script_pubkey: payment.transactions[1].outputs[1].script_pubkey.clone(),
        }]],
    };
    let nothing = BlockUndo::default();
    [
        (
            "blocks/rev00000.dat",
            undo_file(&[("block-1.raw", &nothing), ("block.raw", &spent)], 0),
        ),
        (
            "blocks/rev00001.dat",
            undo_file(&[("block-2.raw", &nothing)], 512),
        ),
    ]
}

#[test]
fn derived_the_undo_files_of_the_examples_are_those_of_their_blocks() {
    for (path, expected) in undo_files() {
        assert_eq!(fs::read(path).unwrap(), expected, "{path}");
    }
}

/// Run on purpose, with `cargo test -- --ignored`, after a change of the blocks.
#[test]
#[ignore = "writes the files that the test above checks"]
fn derived_write_the_undo_files() {
    for (path, bytes) in undo_files() {
        fs::write(path, bytes).unwrap();
    }
}

/// "A record that changed on the disk is never given."
#[test]
fn breaking_a_changed_record_is_never_given() {
    let copy = std::env::temp_dir().join(format!("examples-undo-{}", std::process::id()));
    fs::create_dir_all(&copy).unwrap();
    for name in ["xor.dat", "blk00000.dat", "blk00001.dat", "rev00001.dat"] {
        fs::copy(Path::new("blocks").join(name), copy.join(name)).unwrap();
    }
    let mut changed = fs::read("blocks/rev00000.dat").unwrap();
    let last_coin_byte = changed.len() - 33;
    changed[last_coin_byte] ^= 1;
    fs::write(copy.join("rev00000.dat"), changed).unwrap();

    let opened = BlockDirectory::open(&copy, NetworkMagic::MAINNET).unwrap();
    let found = opened.scan_all_files().into_iter();
    let blocks: Vec<IndexedBlock> = found.flat_map(|file| file.scan.blocks).collect();
    let mut reader = UndoReader::new(&opened);
    let refused = blocks
        .iter()
        .filter(|block| reader.read_undo(block).is_err());
    let refused: Vec<String> = refused.map(|block| block.block_hash.to_string()).collect();
    fs::remove_dir_all(&copy).unwrap();
    assert_eq!(
        refused,
        ["00000000d1145790a8694403d4063f323d499e655c83426834d4ce2f8dd4a2ee"]
    );
}

/// "A bit that changed in a header gives the block another hash": the scan sees nothing, the order
/// has a hole, and the proof of work tells.
#[test]
fn derived_a_changed_header_splits_the_chain_and_loses_its_work() {
    let (whole, end) = scan(&file_of_three_blocks(|_| {}));
    assert_eq!(end, FileEnd::Complete);
    assert_eq!(order_by_header_links(whole).segments.len(), 1);

    let (changed, changed_end) = scan(&file_of_three_blocks(|block| block[NONCE_POSITION] ^= 1));
    assert_eq!(changed_end, FileEnd::Complete);
    assert_eq!(order_by_header_links(changed).segments.len(), 2);

    let mut block = fs::read("block-1.raw").unwrap();
    block[NONCE_POSITION] ^= 1;
    let header = BlockHeader::decode(&mut ByteReader::new(&block)).unwrap();
    assert!(check_proof_of_work(&header, &NetworkParameters::MAINNET).is_err());
}

/// The coinbase of a block from before BIP34 starts with another number than its height.
#[test]
fn neutral_an_old_coinbase_does_not_say_its_height() {
    use bitcoin2050_consensus::{BlockHeight, starts_with_height};
    let block = Block::decode_exact(&fs::read("block.raw").unwrap()).unwrap();
    let coinbase_script = &block.transactions[0].inputs[0].script_sig;
    assert!(!starts_with_height(coinbase_script, BlockHeight::new(170)));
}
