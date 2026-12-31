// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The tables of the section `consensus`, compared with the crate.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test code: a failing unwrap or index is the test failure, with its location"
)]

use std::fs;

use bitcoin2050_consensus::{BLOCK_RULES, HEADER_RULES, Network, NetworkParameters};

fn rows(page: &str) -> Vec<Vec<String>> {
    page.lines()
        .filter_map(|line| line.strip_prefix("| ")?.strip_suffix(" |"))
        .map(|row| {
            let cells = row.split(" | ");
            cells
                .map(|cell| cell.trim_matches('`').to_owned())
                .collect()
        })
        .collect()
}

/// The page has the rules of the crate, all of them, in the order they are checked.
#[test]
fn derived_the_rules_of_the_page_are_those_of_the_crate_in_order() {
    let page = fs::read_to_string("../guide/consensus/errors.md").unwrap();
    let shown: Vec<(String, String)> = rows(&page)
        .into_iter()
        .filter(|cells| cells[0].starts_with("CONSENSUS-"))
        .map(|cells| (cells[0].clone(), cells[1].clone()))
        .collect();
    let of_headers = HEADER_RULES.map(|rule| (rule.identifier, rule.reject_reason));
    let of_blocks = BLOCK_RULES.map(|rule| (rule.identifier, rule.reject_reason));
    let known: Vec<(String, String)> = of_headers
        .into_iter()
        .chain(of_blocks)
        .map(|(identifier, reason)| (identifier.to_owned(), reason.to_owned()))
        .collect();
    assert_eq!(shown, known);
}

/// What a row of the table names, on `network`.
fn height_named(name: &str, network: Network) -> Option<u32> {
    let parameters = NetworkParameters::for_network(network);
    let height = match name {
        "bip34_height" => parameters.bip34_height(),
        "bip66_height" => parameters.bip66_height(),
        "bip65_height" => parameters.bip65_height(),
        "csv_height" => parameters.csv_height(),
        "segwit_height" => parameters.segwit_height(),
        _ => return None,
    };
    Some(height.value())
}

#[test]
fn derived_the_heights_of_the_networks_page_are_those_of_the_crate() {
    let page = fs::read_to_string("../guide/consensus/networks.md").unwrap();
    let columns: [&[Network]; 4] = [
        &[Network::Mainnet],
        &[Network::Testnet3],
        &[Network::Testnet4, Network::Signet],
        &[Network::Regtest],
    ];
    let mut checked_rows = 0;
    for cells in rows(&page) {
        for (position, networks) in columns.iter().enumerate() {
            for &network in *networks {
                let Some(height) = height_named(&cells[0], network) else {
                    continue;
                };
                let shown: u32 = cells[position + 1].replace(',', "").parse().unwrap();
                assert_eq!(shown, height, "{} of {network:?}", cells[0]);
                checked_rows += 1;
            }
        }
    }
    assert_eq!(checked_rows, 5 * 5);
}
