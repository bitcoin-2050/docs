// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The reasons of the section `validation`, compared with the crate.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test code: a failing unwrap or index is the test failure, with its location"
)]

use std::collections::BTreeSet;
use std::fs;

use bitcoin2050_script::{InputError, ScriptError};
use bitcoin2050_utxo_store::{ApplyError, OutPoint};
use bitcoin2050_validation::BlockError;
use bitcoin2050_validation::check::{CheckError, TransactionFault};
use bitcoin2050_validation::verify::{TransactionVerifyFault, VerifyError};

/// The part of the page that explains the reasons.
fn reasons_part(page: &str) -> &str {
    let (_, after_title) = page.split_once("## The reasons").unwrap();
    after_title
        .split_once("## When there is no verdict")
        .unwrap()
        .0
}

/// The names in the first column of the tables of `text`; a cell may hold several.
fn reasons_explained(text: &str) -> BTreeSet<&str> {
    text.lines()
        .filter_map(|line| line.strip_prefix("| `")?.split(" | ").next())
        .flat_map(|cell| cell.split(", "))
        .map(|name| name.trim_matches('`'))
        .collect()
}

fn transaction_reasons() -> Vec<&'static str> {
    [
        TransactionFault::NoInputs,
        TransactionFault::NoOutputs,
        TransactionFault::NegativeOutput { output_index: 0 },
        TransactionFault::OutputTooLarge { output_index: 0 },
        TransactionFault::OutputTotalTooLarge,
        TransactionFault::DuplicateInput { input_index: 0 },
        TransactionFault::CoinbaseScriptSize { size_bytes: 0 },
        TransactionFault::NullPreviousOutput { input_index: 0 },
    ]
    .map(TransactionFault::reject_reason)
    .to_vec()
}

fn block_reasons() -> Vec<&'static str> {
    let outpoint = OutPoint {
        txid: [0; 32],
        output_index: 0,
    };
    let transaction_position = 0;
    let of_check = [
        CheckError::LegacySigOpsTooMany { sigop_count: 0 },
        CheckError::MerkleRootMismatch,
        CheckError::MutatedMerkleTree,
        CheckError::SizeLimits,
        CheckError::FirstTransactionNotCoinbase,
        CheckError::SecondCoinbase {
            transaction_position,
        },
        CheckError::WitnessReservedValueSize,
        CheckError::WitnessCommitmentMismatch,
        CheckError::UnexpectedWitness,
        CheckError::WeightTooHigh { weight_units: 0 },
    ]
    .map(BlockError::Check);
    let of_connection = [
        ApplyError::MissingCoin {
            outpoint,
            transaction_position,
        },
        ApplyError::DuplicateCoin {
            outpoint,
            transaction_position,
        },
    ]
    .map(BlockError::Connect);
    let of_verification = [
        VerifyError::FeeTotalOutOfRange,
        VerifyError::SigOpCostTooHigh { sigop_cost: 0 },
        VerifyError::CoinbaseRewardTooHigh {
            reward_sats: 0,
            allowed_sats: 0,
        },
    ]
    .map(BlockError::Verify);
    of_check
        .iter()
        .chain(&of_connection)
        .chain(&of_verification)
        .map(|error| error.reject_reason().unwrap())
        .collect()
}

fn reasons_with_coins() -> Vec<&'static str> {
    [
        TransactionVerifyFault::PrematureCoinbaseSpend {
            input_index: 0,
            depth_blocks: 0,
        },
        TransactionVerifyFault::InputValueOutOfRange { input_index: 0 },
        TransactionVerifyFault::OutputsExceedInputs {
            input_sats: 0,
            output_sats: 0,
        },
        TransactionVerifyFault::SequenceLocked {
            last_locked_height: 0,
            last_locked_time: 0,
        },
        TransactionVerifyFault::InputRejected {
            input_index: 0,
            error: InputError::Script(ScriptError::EvalFalse),
        },
    ]
    .iter()
    .map(TransactionVerifyFault::reject_reason)
    .collect()
}

#[test]
fn derived_the_reasons_of_the_page_are_those_of_the_crate() {
    let page = fs::read_to_string("../guide/validation/errors.md").unwrap();
    let mut known: BTreeSet<&str> = transaction_reasons().into_iter().collect();
    known.extend(block_reasons());
    known.extend(reasons_with_coins());
    // The work of a header, whose errors are those of `consensus`.
    known.insert("high-hash");
    assert_eq!(reasons_explained(reasons_part(&page)), known);
}

/// A reason missing from this list, and the reader shuts out the real block after its bad copy.
#[test]
fn derived_every_reason_of_a_bad_copy_is_said_to_be_one() {
    let page = fs::read_to_string("../guide/validation/errors.md").unwrap();
    let (_, after_title) = page.split_once("## The block, or your copy of it").unwrap();
    let (about_copies, _) = after_title.split_once("## The reasons").unwrap();
    let errors_of_a_copy = [
        CheckError::MerkleRootMismatch,
        CheckError::MutatedMerkleTree,
        CheckError::WitnessReservedValueSize,
        CheckError::WitnessCommitmentMismatch,
        CheckError::UnexpectedWitness,
        // Two hashes of the Merkle tree, given as the only transaction.
        CheckError::FirstTransactionNotCoinbase,
    ];
    for error in errors_of_a_copy {
        let reason = error.reject_reason().unwrap();
        assert!(about_copies.contains(&format!("`{reason}`")), "{reason}");
    }
}
