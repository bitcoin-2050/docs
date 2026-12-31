// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! What every page of this guide respects.

mod support;

use std::collections::BTreeSet;

use bitcoin2050_docs_site_builder::guide::SUMMARY_FILE;
use bitcoin2050_docs_site_builder::head::NOT_FOUND_SOURCE;
use bitcoin2050_docs_site_builder::page_check::check_search_texts;
use support::{every_code_block, language_name, markdown_files, pages, read_page, summary};

/// What every section ends with, besides its own pages. In a small one, the first of them speaks of
/// the two other subjects, each under its heading.
const FINAL_PAGE: &str = "how-it-works.md";
const FINAL_SUBJECTS: [(&str, &str); 2] = [("safety.md", "## Safety"), ("errors.md", "## Errors")];
/// The section about the node is not one about a library: it ends with what goes wrong, and with what
/// is missing.
const NODE_SECTION: &str = "node/";
const FINAL_PAGES_OF_THE_NODE: [&str; 2] = ["node/trouble.md", "node/not-yet.md"];
/// What the first page of every section says.
const HEADINGS_OF_EVERY_SECTION: [&str; 2] = ["## Install", "## Limits"];

/// The fences a page may use. An example that needs a node or a file is `rust,no_run`: compiled,
/// not run. `sh,no_run` needs the real network, or builds something; `powershell,no_run` changes a
/// Windows computer. No example is left out of the checks.
const FENCES: [&str; 10] = [
    "rust",
    "rust,no_run",
    "c",
    "cmake",
    "sh",
    "sh,no_run",
    "powershell,no_run",
    "toml",
    "text",
    "json",
];

#[test]
fn passing_every_file_of_the_guide_is_in_the_summary() {
    let listed: BTreeSet<String> = pages().into_iter().map(|page| page.source).collect();
    let mut found: BTreeSet<String> = markdown_files().into_iter().collect();
    assert!(found.remove(SUMMARY_FILE));
    assert!(found.remove(NOT_FOUND_SOURCE));
    assert_eq!(listed, found);
}

#[test]
fn breaking_no_example_escapes_the_checks() {
    for (source, block) in every_code_block() {
        let place = format!("{source}, line {}", block.line_number);
        assert!(
            FENCES.contains(&block.language.as_str()),
            "{place}: {}",
            block.language
        );
        // A line that rustdoc hides is shown by other readers of Markdown: an example has none.
        let hides_a_line = block.code.lines().any(|line| line.starts_with("# "));
        let is_rust = language_name(&block.language) == "rust";
        assert!(!(is_rust && hides_a_line), "{place}");
    }
}

/// What stops a program where an error should be handled.
const WORDS_THAT_PANIC: [&str; 5] = [
    ".unwrap()",
    ".expect(",
    "panic!(",
    "unreachable!(",
    "todo!(",
];

/// True when `line` takes an element or a part of something by its position: `bytes[..80]`.
fn takes_by_position(line: &str) -> bool {
    line.match_indices('[').any(|(position, _)| {
        let before = line.get(..position).unwrap_or_default();
        before.ends_with(|last: char| {
            last.is_ascii_alphanumeric() || matches!(last, '_' | ')' | ']' | '?')
        })
    })
}

/// A reader copies an example, and gives it bytes of a stranger: a short file, an empty list. None
/// of them may panic then. A constant whole range (`[..]`) is always there.
#[test]
fn breaking_no_example_panics_on_what_it_is_given() {
    assert!(takes_by_position("let first = bytes[0];"));
    assert!(!takes_by_position(
        "let first: [u8; 4] = [0; 4]; vec![0]; &[1]"
    ));
    for (source, block) in every_code_block() {
        if language_name(&block.language) != "rust" {
            continue;
        }
        for line in block.code.lines() {
            let code = line.split("//").next().unwrap_or(line).replace("[..]", "");
            // An assertion states what the example shows; it handles nothing.
            let is_assertion = code.trim_start().starts_with("assert");
            let can_panic = WORDS_THAT_PANIC.iter().any(|word| code.contains(word));
            assert!(!can_panic, "{source}: {line}");
            assert!(
                is_assertion || !takes_by_position(&code),
                "{source}: {line}"
            );
        }
    }
}

/// The pages whose example says that something is good, moves a chain or keeps coins.
const PAGES_THAT_JUDGE: [&str; 55] = [
    "node/regtest-miner.md",
    "first-program.md",
    "block-files/go-through-the-chain.md",
    "consensus/check-a-header.md",
    "consensus/place-of-a-block.md",
    "p2p/download-blocks.md",
    "p2p/get-the-headers.md",
    "p2p/watch-blocks.md",
    "script/many-inputs.md",
    "script/relay-rules.md",
    "script/verify-a-transaction.md",
    "snapshot/read-the-coins.md",
    "swiftsync/ask-and-answer.md",
    "swiftsync/check-a-chain.md",
    "utxo-store/apply-and-undo.md",
    "utxo-store/load-a-whole-set.md",
    "validation/a-few-blocks.md",
    "validation/a-received-block.md",
    "validation/coins-on-disk.md",
    "validation/follow-a-chain.md",
    "validation/from-files.md",
    "validation/reorganisations.md",
    "validation/what-is-left.md",
    "script/what-to-sign.md",
    "primitives/write.md",
    "zstd/frames.md",
    "zstd/strangers.md",
    "mempool-cluster/best-order.md",
    "mempool-cluster/compare.md",
    "miniscript/read-a-script.md",
    "miniscript/write-and-spend.md",
    "block-template/next-block.md",
    "block-template/waiting-transactions.md",
    "block-template/mine-it.md",
    "block-template/check-a-proposal.md",
    "ipc/mine-and-send.md",
    "zmtp/hear-about-blocks.md",
    "p521-schnorr/sign.md",
    "p521-schnorr/many.md",
    "p521-schnorr/commitments.md",
    "p521-schnorr/key-tree.md",
    "p521-schnorr-rs/sign.md",
    "p521-schnorr-rs/many.md",
    "p521-schnorr-rs/commitments.md",
    "p521-schnorr-rs/key-tree.md",
    "p521-schnorr/joint.md",
    "p521-schnorr-rs/joint.md",
    "p521-schnorr/threshold.md",
    "p521-schnorr-rs/threshold.md",
    "p521-schnorr/adaptor.md",
    "p521-schnorr-rs/adaptor.md",
    "shrincs/sign.md",
    "shrincs/stateful.md",
    "shrincs-rs/sign.md",
    "shrincs-rs/stateful.md",
];
/// How such a page warns: what it leaves out, or what can cost money.
const WARNINGS: [&str; 3] = [
    "**Not checked here:**",
    "## Before you sign",
    "**The fee is what the outputs leave of the inputs",
];

/// The reader who copies the first example has read what it does not check.
#[test]
fn derived_what_is_not_checked_is_said_before_the_example() {
    for source in PAGES_THAT_JUDGE {
        let page = read_page(source);
        let first_example = ["```rust", "```c\n"]
            .iter()
            .filter_map(|fence| page.find(fence))
            .min();
        let before_examples = &page[..first_example.unwrap()];
        let warns = WARNINGS
            .iter()
            .any(|warning| before_examples.contains(warning));
        assert!(warns, "{source}");
    }
}

#[test]
fn neutral_every_page_opens_with_one_title() {
    for page in pages() {
        let markdown = read_page(&page.source);
        // After its title and its description for the search engines.
        let third_line = markdown.lines().nth(2).unwrap();
        assert!(third_line.starts_with("# "), "{}", page.source);
        let mut is_in_code = false;
        let mut title_count = 0;
        for line in markdown.lines() {
            is_in_code ^= line.starts_with("```");
            title_count += usize::from(!is_in_code && line.starts_with("# "));
        }
        assert_eq!(title_count, 1, "{}", page.source);
    }
}

#[test]
fn inverse_every_section_is_made_in_the_same_way() {
    for section in summary()
        .sections()
        .filter(|section| !section.pages.is_empty())
    {
        let first_page = section.entry.source.as_deref().unwrap();
        let directory = first_page.strip_suffix("README.md").unwrap();
        let sources: BTreeSet<&str> = section
            .pages
            .iter()
            .filter_map(|entry| entry.source.as_deref())
            .collect();
        let markdown = read_page(first_page);
        for heading in HEADINGS_OF_EVERY_SECTION {
            assert!(markdown.contains(heading), "{first_page}: {heading}");
        }
        if directory == NODE_SECTION {
            for name in FINAL_PAGES_OF_THE_NODE {
                assert!(sources.contains(name), "{name}");
            }
            continue;
        }
        let final_page = format!("{directory}{FINAL_PAGE}");
        assert!(sources.contains(final_page.as_str()), "{final_page}");
        let final_text = read_page(&final_page);
        for (name, heading) in FINAL_SUBJECTS {
            let has_its_page = sources.contains(format!("{directory}{name}").as_str());
            assert!(
                has_its_page || final_text.contains(heading),
                "{directory}{name}"
            );
        }
    }
}

#[test]
fn derived_every_page_has_a_title_and_a_description_of_its_own() {
    check_search_texts(&pages()).unwrap();
}

/// The text of a page without its examples.
fn prose_of(markdown: &str) -> String {
    let mut is_in_code = false;
    let mut prose = String::new();
    for line in markdown.lines() {
        let is_fence = line.starts_with("```");
        is_in_code ^= is_fence;
        if !is_in_code && !is_fence {
            prose.push_str(line);
            prose.push('\n');
        }
    }
    prose
}

/// A page that names another library leads to it, once at least: the reader need not look for it.
#[test]
fn derived_a_page_that_names_another_library_links_to_it() {
    let summary = summary();
    let libraries: Vec<(&str, &str)> = summary
        .sections()
        .filter(|section| !section.pages.is_empty())
        .filter_map(|section| {
            let first_page = section.entry.source.as_deref()?;
            Some((
                section.entry.title.as_str(),
                first_page.strip_suffix("README.md")?,
            ))
        })
        .collect();
    for page in pages() {
        let prose = prose_of(&read_page(&page.source));
        for (name, directory) in &libraries {
            let is_its_own_section = page.source.starts_with(directory);
            let names_it = prose.contains(&format!("`{name}`"));
            let links_to_it = prose.contains(&format!("({directory}"))
                || prose.contains(&format!("(../{directory}"));
            assert!(
                is_its_own_section || !names_it || links_to_it,
                "{} names {name} without a link",
                page.source
            );
        }
    }
}
