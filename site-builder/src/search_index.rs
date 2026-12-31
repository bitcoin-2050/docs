// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The index of the search. mdBook makes it, with the addresses of its own files in it: they are
//! replaced by those of the site.

use crate::address::{address_of, source_of_generated_file};

/// What comes before and after the addresses, in the file mdBook writes.
const ADDRESSES_START: &str = "\"doc_urls\":[";
const ADDRESSES_END: &str = "]";

/// What mdBook writes between a page and its heading, and what the site writes everywhere else.
const BOOK_SEPARATOR: &str = " \u{bb} ";
const SITE_SEPARATOR: &str = " | ";

/// `index` with the addresses of the site and its separator; `None` when it holds no list of addresses.
#[must_use]
pub fn with_site_addresses(index: &str) -> Option<String> {
    let (before, rest) = index.split_once(ADDRESSES_START)?;
    let (addresses, after) = rest.split_once(ADDRESSES_END)?;
    let site_addresses: Vec<String> = addresses
        .split(',')
        .filter(|quoted| !quoted.is_empty())
        .map(|quoted| site_address(quoted.trim_matches('"')))
        .map(|address| format!("\"{address}\""))
        .collect();
    let joined = site_addresses.join(",");
    let content = after.replace(BOOK_SEPARATOR, SITE_SEPARATOR);
    Some(format!(
        "{before}{ADDRESSES_START}{joined}{ADDRESSES_END}{content}"
    ))
}

fn site_address(generated_address: &str) -> String {
    let (file, fragment) = match generated_address.split_once('#') {
        Some((file, fragment)) => (file, format!("#{fragment}")),
        None => (generated_address, String::new()),
    };
    match source_of_generated_file(file) {
        Some(source) => format!("{}{fragment}", address_of(&source)),
        None => generated_address.to_owned(),
    }
}
