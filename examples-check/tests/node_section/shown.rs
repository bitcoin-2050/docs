// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! What a page shows: its commands, and what they print.

use std::fs;
use std::path::{Path, PathBuf};

use bitcoin2050_docs_site_builder::markdown::code_blocks;

/// The commands a page plays. Those that need the real network, or that build the node, are
/// `sh,no_run`.
const PLAYED_FENCE: &str = "sh";
const OUTPUT_FENCES: [&str; 2] = ["text", "json"];
/// Stands in an output for what changes each time: a hash, an address, a few lines.
const ANYTHING: &str = "...";

pub(crate) fn section_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../guide/node")
}

/// The pages of the section, by name.
pub(crate) fn pages() -> Vec<(String, String)> {
    let mut pages = Vec::new();
    for listed in fs::read_dir(section_directory()).unwrap() {
        let path = listed.unwrap().path();
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        pages.push((name, fs::read_to_string(path).unwrap()));
    }
    pages.sort();
    assert_ne!(pages.len(), 0);
    pages
}

/// Commands played together, and what the page says they print.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) line_number: usize,
    pub(crate) commands: String,
    pub(crate) output: Option<String>,
}

/// The steps of a page, in order. An output belongs to the commands just before it.
pub(crate) fn steps_of(markdown: &str) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    let mut follows_commands = false;
    for block in code_blocks(markdown) {
        let is_output = OUTPUT_FENCES.contains(&block.language.as_str());
        if is_output && follows_commands {
            steps.last_mut().unwrap().output = Some(block.code.clone());
        }
        follows_commands = block.language == PLAYED_FENCE;
        if follows_commands {
            steps.push(Step {
                line_number: block.line_number,
                commands: block.code,
                output: None,
            });
        }
    }
    steps
}

/// True when `printed` is what the page shows, `...` standing for anything.
pub(crate) fn is_as_shown(shown: &str, printed: &str) -> bool {
    let parts: Vec<&str> = shown.trim().split(ANYTHING).collect();
    let printed = printed.trim();
    let [first, between @ .., last] = parts.as_slice() else {
        return shown.trim() == printed;
    };
    let Some(mut rest) = printed.strip_prefix(first) else {
        return false;
    };
    for part in between {
        let Some((_, after_part)) = rest.split_once(part) else {
            return false;
        };
        rest = after_part;
    }
    rest.ends_with(last)
}

#[test]
fn passing_an_output_belongs_to_the_commands_before_it() {
    let markdown = "```sh\none\n```\n\nIt prints:\n\n```text\n1\n```\n\n```text\nalone\n```\n";
    let step = Step {
        line_number: steps_of(markdown)[0].line_number,
        commands: "one\n".to_owned(),
        output: Some("1\n".to_owned()),
    };
    assert_eq!(steps_of(markdown), [step]);
}

#[test]
fn neutral_commands_for_the_real_network_are_not_played() {
    let markdown = "```sh,no_run\nbitcoin2050d\n```\n\n```text\nits log\n```\n";
    assert_eq!(steps_of(markdown), []);
}

#[test]
fn breaking_an_output_that_differs_is_seen() {
    assert!(!is_as_shown("1.50000000", "1.60000000"));
    assert!(!is_as_shown("height ... of 101", "height 7 of 102"));
    assert!(!is_as_shown("one ... two ... three", "one three"));
    assert!(!is_as_shown("one", "one and more"));
}

#[test]
fn inverse_three_dots_stand_for_anything() {
    assert!(is_as_shown("1.5\n", "1.5"));
    assert!(is_as_shown("bcrt1...", "bcrt1qhvzg5sahg"));
    assert!(is_as_shown(
        "{\n  \"a\": 1,\n...\n}",
        "{\n  \"a\": 1,\n  \"b\": 2\n}"
    ));
    assert!(is_as_shown("...", ""));
}
