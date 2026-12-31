// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The addresses: the READMEs of the libraries and other sites lead to them.

use bitcoin2050_docs_site_builder::address::{
    address_of, canonical_address_of, generated_file_of, resolve, site_file_of,
    source_of_generated_file,
};
use bitcoin2050_docs_site_builder::links::{LinkTarget, target_of};

#[test]
fn passing_each_kind_of_page_has_its_address() {
    assert_eq!(address_of("README.md"), "/");
    assert_eq!(address_of("which-one.md"), "/which-one/");
    assert_eq!(address_of("script/README.md"), "/script/");
    assert_eq!(address_of("script/errors.md"), "/script/errors/");
    assert_eq!(
        canonical_address_of("script/README.md"),
        "https://docs.bitcoin2050.org/script/"
    );
}

#[test]
fn breaking_a_link_above_the_root_leads_nowhere() {
    assert_eq!(resolve("script/errors.md", "../../secret.html"), None);
    assert_eq!(target_of("README.md", "../secret.html"), None);
}

#[test]
fn neutral_a_link_to_another_site_stays() {
    for link in [
        "https://github.com/bitcoin-2050",
        "mailto:someone@example.org",
    ] {
        assert_eq!(
            target_of("script/README.md", link),
            Some(LinkTarget::Elsewhere)
        );
    }
}

#[test]
fn inverse_the_file_of_a_page_gives_its_source_back() {
    for source in [
        "README.md",
        "which-one.md",
        "script/README.md",
        "script/errors.md",
    ] {
        let generated = generated_file_of(source);
        assert_eq!(
            source_of_generated_file(&generated).as_deref(),
            Some(source)
        );
    }
}

/// The host serves the `index.html` of a directory at the address of the directory.
#[test]
fn derived_the_file_of_a_page_is_the_index_of_its_address() {
    for source in ["README.md", "script/README.md", "script/errors.md"] {
        assert_eq!(
            format!("/{}", site_file_of(source)),
            format!("{}index.html", address_of(source))
        );
    }
}
