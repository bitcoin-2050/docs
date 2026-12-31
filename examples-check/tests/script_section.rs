// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The tables of the section `script`, compared with the crate: a table goes stale in silence, and an
//! example does not.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test code: a failing unwrap or index is the test failure, with its location"
)]

use std::collections::BTreeSet;
use std::fs;

use bitcoin2050_consensus::{BlockHeight, Network};
use bitcoin2050_primitives::BlockHash;
use bitcoin2050_script::{ScriptError, ScriptFlags, ScriptRule};

const ERRORS_PAGE: &str = "../guide/script/errors.md";
const OLD_BLOCKS_PAGE: &str = "../guide/script/old-blocks.md";

/// The title of the part of the errors page about blocks, and of the one about relay.
const BLOCK_PART: &str = "## Script errors, in a block";
const RELAY_PART: &str = "## Script errors, for relay only";

fn rows(page: &str) -> impl Iterator<Item = Vec<&str>> {
    page.lines()
        .filter_map(|line| line.strip_prefix("| ")?.strip_suffix(" |"))
        .map(|row| row.split(" | ").collect())
}

/// The names in the first column of the tables of `text`: `EVAL_FALSE`.
fn names_explained(text: &str) -> BTreeSet<&str> {
    rows(text)
        .filter_map(|cells| cells[0].strip_prefix('`')?.strip_suffix('`'))
        .collect()
}

fn block_and_relay_parts(page: &str) -> (&str, &str) {
    let (_, scripts) = page.split_once(BLOCK_PART).unwrap();
    scripts.split_once(RELAY_PART).unwrap()
}

#[test]
fn passing_every_script_error_is_explained() {
    let page = fs::read_to_string(ERRORS_PAGE).unwrap();
    let explained = names_explained(&page);
    for error in ScriptError::ALL {
        assert!(explained.contains(error.name()), "{}", error.name());
    }
}

#[test]
fn inverse_every_name_explained_is_that_of_an_error() {
    let page = fs::read_to_string(ERRORS_PAGE).unwrap();
    let (block_part, relay_part) = block_and_relay_parts(&page);
    let known: BTreeSet<&str> = ScriptError::ALL.map(ScriptError::name).into();
    let explained = &names_explained(block_part) | &names_explained(relay_part);
    assert_eq!(explained, known);
}

#[test]
fn breaking_no_error_is_said_to_be_of_a_block_and_of_relay_only() {
    let page = fs::read_to_string(ERRORS_PAGE).unwrap();
    let (block_part, relay_part) = block_and_relay_parts(&page);
    let relay_names = names_explained(relay_part);
    assert!(names_explained(block_part).is_disjoint(&relay_names));
    // Every rule that keeps something for later is one of relay.
    for error in ScriptError::ALL {
        let is_kept_for_later = error.name().starts_with("DISCOURAGE_");
        assert!(
            !is_kept_for_later || relay_names.contains(error.name()),
            "{error:?}"
        );
    }
}

/// The three heights of a row of the table, and the rule of its first cell.
fn rule_of_row(name: &str) -> Option<ScriptRule> {
    let rules = [
        ("BIP66", ScriptRule::StrictDer),
        ("BIP65", ScriptRule::CheckLockTimeVerify),
        ("BIP112", ScriptRule::CheckSequenceVerify),
        ("BIP147", ScriptRule::NullDummy),
    ];
    rules
        .into_iter()
        .find(|(bip, _)| name.contains(&format!("({bip})")))
        .map(|(_, rule)| rule)
}

#[test]
fn derived_the_heights_of_the_table_are_those_of_the_crate() {
    let page = fs::read_to_string(OLD_BLOCKS_PAGE).unwrap();
    let any_hash = BlockHash::default();
    let mut checked_rows = 0;
    for cells in rows(&page) {
        let Some(rule) = rule_of_row(cells[0]) else {
            continue;
        };
        checked_rows += 1;
        for (cell, network) in [(cells[1], Network::Mainnet), (cells[2], Network::Testnet3)] {
            let first_height: u32 = cell.replace(',', "").parse().unwrap();
            let rules_at =
                |height| ScriptFlags::for_block(network, BlockHeight::new(height), &any_hash);
            assert!(
                rules_at(first_height).enforces(rule),
                "{network:?} {rule:?}"
            );
            assert!(
                !rules_at(first_height - 1).enforces(rule),
                "{network:?} {rule:?}"
            );
        }
    }
    assert_eq!(checked_rows, 4);
}

/// The blocks the page names have rules of their own, and only on their network.
#[test]
fn neutral_an_exception_of_the_page_changes_nothing_on_another_network() {
    let page = fs::read_to_string(OLD_BLOCKS_PAGE).unwrap();
    let height = BlockHeight::new(900_000);
    let mut checked_rows = 0;
    for cells in rows(&page) {
        let network = match cells[0] {
            "Mainnet" => Network::Mainnet,
            "Testnet3" => Network::Testnet3,
            _ => continue,
        };
        let block_hash: BlockHash = cells[1].trim_matches('`').parse().unwrap();
        let rules = ScriptFlags::for_block(network, height, &block_hash);
        let loses_p2sh = cells[2].contains("P2SH");
        assert!(!rules.enforces(ScriptRule::Taproot));
        assert_eq!(rules.enforces(ScriptRule::PayToScriptHash), !loses_p2sh);
        let elsewhere = ScriptFlags::for_block(Network::Signet, height, &block_hash);
        assert_eq!(elsewhere, ScriptFlags::POST_TAPROOT);
        checked_rows += 1;
    }
    assert_eq!(checked_rows, 3);
}
