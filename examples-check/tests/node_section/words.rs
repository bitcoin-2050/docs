// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! What the pages say, beside what they play: the options, the commands, the messages and the numbers
//! are those of the node.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use bitcoin2050_consensus::{ChainParameters, Network};
use bitcoin2050_docs_site_builder::markdown::code_blocks;
use bitcoin2050_snapshot::pinned_anchors;

use crate::player::printed_by;
use crate::programs::help_of;
use crate::shown::pages;

const PROGRAMS_WITH_OPTIONS: [&str; 5] = [
    "bitcoin2050d",
    "bitcoin2050-cli",
    "bitcoin2050-tx",
    "bitcoin2050-util",
    "bitcoin2050-wallet",
];
const CLIENT: &str = "bitcoin2050-cli";
/// What the page says once the node lacks none.
const NOTHING_IS_MISSING: &str = "has every command and every option";
/// Where the options that the node lacks are.
const MISSING_OPTIONS_START: &str = "\n## Options\n";
/// The names of the options that the node most in use has, in its version 32.1.
const OPTIONS_OF_OTHER_NODES: &str = include_str!("options_of_other_nodes.txt");
/// Commands that the pages name: the list of `help`, made for every day, leaves them out.
const LEFT_OUT_OF_THE_LIST: [&str; 6] = [
    "generatetoaddress",
    "getmempoolfeeratediagram",
    "getorphantxs",
    "invalidateblock",
    "reconsiderblock",
    "setmocktime",
];

fn page(name: &str) -> String {
    let (_, markdown) = pages()
        .into_iter()
        .find(|(found, _)| found == name)
        .unwrap();
    markdown
}

/// What stands between backticks, outside the examples.
fn quoted_in(markdown: &str) -> Vec<String> {
    let mut is_in_code = false;
    let mut quoted = Vec::new();
    for line in markdown.lines() {
        if line.starts_with("```") {
            is_in_code = !is_in_code;
        } else if !is_in_code {
            quoted.extend(line.split('`').skip(1).step_by(2).map(str::to_owned));
        }
    }
    quoted
}

/// The lines of the commands that a page shows, played or not.
fn command_lines(markdown: &str) -> Vec<String> {
    code_blocks(markdown)
        .into_iter()
        .filter(|block| block.language.starts_with("sh"))
        .flat_map(|block| {
            let lines: Vec<String> = block.code.lines().map(str::to_owned).collect();
            lines
        })
        .collect()
}

/// `prune` for `-prune=550`.
fn option_name(word: &str) -> Option<&str> {
    let name = word.strip_prefix('-')?.split('=').next()?;
    let is_a_name = name.starts_with(|first: char| first.is_ascii_lowercase())
        && name
            .chars()
            .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit());
    is_a_name.then_some(name)
}

/// The options given to the programs of the node on a line of commands, and in the prose.
fn options_of(markdown: &str) -> BTreeSet<String> {
    let mut words: Vec<String> = quoted_in(markdown)
        .iter()
        .flat_map(|quoted| quoted.split(' ').map(str::to_owned).collect::<Vec<_>>())
        .collect();
    for line in command_lines(markdown) {
        if let Some(position) = line.find("bitcoin2050") {
            let command = line[position..].split(['|', ')']).next().unwrap();
            words.extend(command.split(' ').map(str::to_owned));
        }
    }
    words
        .iter()
        .filter_map(|word| option_name(word))
        .map(str::to_owned)
        .collect()
}

/// The commands sent to the node on a line: the first word after the options.
fn commands_sent_by(line: &str) -> Vec<&str> {
    line.split(CLIENT)
        .skip(1)
        .filter_map(|after| {
            after
                .split_whitespace()
                .find(|word| !word.starts_with('-'))
                .map(|word| word.trim_end_matches(')'))
        })
        .filter(|word| word.bytes().all(|byte| byte.is_ascii_lowercase()))
        .collect()
}

/// The commands that the node knows, as it lists them.
fn known_commands() -> &'static BTreeSet<String> {
    static KNOWN: OnceLock<BTreeSet<String>> = OnceLock::new();
    KNOWN.get_or_init(ask_for_the_commands)
}

fn ask_for_the_commands() -> BTreeSet<String> {
    let mut commands = "bitcoin2050d -regtest\nbitcoin2050-cli -regtest help\n".to_owned();
    for left_out in LEFT_OUT_OF_THE_LIST {
        // One that the node does not have is an error, which names it later in the line.
        commands.push_str("bitcoin2050-cli -regtest help ");
        commands.push_str(left_out);
        commands.push_str(" | head -1\n");
    }
    let listed = printed_by("help", &commands);
    listed
        .lines()
        .filter(|line| !line.starts_with("=="))
        .filter_map(|line| line.split(' ').next())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Every source file of the node and of the crates it is made of, end to end.
fn source_of_the_node() -> String {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut directories = vec![workspace.join("node/src")];
    for listed in fs::read_dir(workspace.join("crates")).unwrap() {
        directories.push(listed.unwrap().path().join("src"));
    }
    let mut source = String::new();
    while let Some(directory) = directories.pop() {
        for listed in fs::read_dir(&directory).unwrap() {
            let path = listed.unwrap().path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                source.push_str(&fs::read_to_string(path).unwrap());
            }
        }
    }
    source
}

/// The messages that the page of the troubles explains: first cell of a table, or a line of a list.
fn messages_explained_in(markdown: &str) -> Vec<String> {
    markdown
        .lines()
        .filter_map(|line| {
            line.strip_prefix("| `")
                .or_else(|| line.strip_prefix("- `"))
        })
        .filter_map(|after| after.split('`').next())
        .map(str::to_owned)
        .collect()
}

/// Whether the help of the programs has this option.
fn is_known_option(help: &str, option: &str) -> bool {
    let ends = [" ", "=", "\n", "["];
    ends.iter()
        .any(|end| help.contains(&format!("-{option}{end}")))
}

/// A page without its list of missing options, and that list.
fn without_missing_options(markdown: &str) -> (String, String) {
    let Some((before, list)) = markdown.split_once(MISSING_OPTIONS_START) else {
        return (markdown.to_owned(), String::new());
    };
    let (list, after) = list.split_once("\n## ").unwrap();
    (format!("{before}\n{after}"), list.to_owned())
}

#[test]
fn passing_every_option_named_exists() {
    let help: String = PROGRAMS_WITH_OPTIONS.map(help_of).concat();
    let mut named_count = 0;
    for (name, markdown) in pages() {
        for option in options_of(&without_missing_options(&markdown).0) {
            assert!(is_known_option(&help, &option), "{name}.md: -{option}");
            named_count += 1;
        }
    }
    assert_ne!(named_count, 0);
}

#[test]
fn breaking_no_missing_option_exists() {
    let help = help_of("bitcoin2050d");
    let not_yet = page("not-yet");
    let (_, list) = without_missing_options(&not_yet);
    let missing = options_of(&list);
    // The page has the list of them, or says that there is none.
    assert_eq!(missing.is_empty(), not_yet.contains(NOTHING_IS_MISSING));
    for option in missing {
        assert!(!is_known_option(&help, &option), "-{option}");
    }
}

/// Whoever comes from another node must find here each option that this one refuses.
#[test]
fn derived_every_option_of_other_nodes_is_there_or_on_the_page() {
    let help = help_of("bitcoin2050d");
    let (_, list) = without_missing_options(&page("not-yet"));
    let missing = options_of(&list);
    let elsewhere: Vec<&str> = OPTIONS_OF_OTHER_NODES.split_whitespace().collect();
    assert_ne!(elsewhere.len(), 0);
    for option in elsewhere {
        let is_said_missing = missing.iter().any(|missing| missing == option);
        assert!(
            is_said_missing || is_known_option(&help, option),
            "-{option}"
        );
    }
}

#[test]
fn passing_every_command_sent_exists() {
    let known = known_commands();
    let mut sent_count = 0;
    for (name, markdown) in pages() {
        for line in command_lines(&markdown) {
            for command in commands_sent_by(&line) {
                assert!(known.contains(command), "{name}.md: {command}");
                sent_count += 1;
            }
        }
    }
    assert_ne!(sent_count, 0);
    let table = page("rpc");
    let table = table.split("## What you can call").nth(1).unwrap();
    let mut listed_count = 0;
    for row in table.lines().filter(|line| line.starts_with("| the ")) {
        for command in quoted_in(row) {
            assert!(known.contains(&command), "rpc.md: {command}");
            listed_count += 1;
        }
    }
    assert_ne!(listed_count, 0);
}

/// Some shells write what follows `<<<` in a file, a password too.
#[test]
fn breaking_no_command_takes_its_input_from_a_here_string() {
    for (name, markdown) in pages() {
        for line in command_lines(&markdown) {
            assert!(!line.contains("<<<"), "{name}.md: {line}");
        }
    }
}

/// The day the node has one of them, its page has to say so.
#[test]
fn breaking_no_missing_command_exists() {
    let known = known_commands();
    let on_the_page: BTreeSet<String> = quoted_in(&page("not-yet")).into_iter().collect();
    assert_ne!(known.len(), 0);
    assert_ne!(on_the_page.len(), 0);
    let present: Vec<&String> = on_the_page.intersection(known).collect();
    assert!(present.is_empty(), "{present:?}");
}

/// What needs the real network, or builds something, is shown and not played. The rest is played.
#[test]
fn inverse_what_can_be_played_is_played() {
    let mut shown_only_count = 0;
    for (name, markdown) in pages() {
        for block in code_blocks(&markdown) {
            let is_shown_only = block.language == "sh,no_run";
            shown_only_count += usize::from(is_shown_only);
            let is_for_regtest =
                block.code.contains("bitcoin2050") && block.code.contains("-regtest");
            let builds = block.code.starts_with("cargo run");
            assert!(
                !(is_shown_only && is_for_regtest) || builds,
                "{name}.md, line {}",
                block.line_number
            );
        }
    }
    assert_ne!(shown_only_count, 0);
}

#[test]
fn derived_every_message_explained_is_one_of_the_node() {
    let source = source_of_the_node();
    let messages = messages_explained_in(&page("trouble"));
    assert_ne!(messages.len(), 0);
    for message in messages {
        for part in message.split('…') {
            // The system's own words, after those of the node.
            let part = part.trim().trim_end_matches("Address already in use");
            assert!(source.contains(part.trim()), "{message}");
        }
    }
}

/// `966,143`, as the pages write it.
fn with_commas(number: u32) -> String {
    let digits = number.to_string();
    let (thousands, rest) = digits.split_at(digits.len() - 3);
    format!("{thousands},{rest}")
}

#[test]
fn derived_what_is_taken_on_trust_is_what_the_page_says() {
    let first_start = page("first-start");
    let heights: Vec<String> = pinned_anchors(Network::Mainnet)
        .iter()
        .map(|anchor| with_commas(anchor.base_height()))
        .collect();
    let (last, others) = heights.split_last().unwrap();
    let snapshots = format!("at blocks {} and {last}", others.join(", "));
    assert!(first_start.contains(&snapshots), "{snapshots}");

    let assumed = ChainParameters::MAINNET.assumed_valid_block().unwrap();
    let signatures = format!("before block {}", with_commas(assumed.height.value()));
    assert!(first_start.contains(&signatures), "{signatures}");
}

#[test]
fn derived_the_guide_asks_for_the_rust_of_the_node() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../node/Cargo.toml");
    let manifest = fs::read_to_string(manifest).unwrap();
    let after_name = manifest.split("\nrust-version = \"").nth(1).unwrap();
    let version = after_name.split('"').next().unwrap();
    let sentence = format!("You need Rust {version} or later");
    assert!(page("run-it").contains(&sentence), "{sentence}");
}

#[test]
fn derived_the_ports_are_those_of_the_programs() {
    let help = help_of(CLIENT).replace("\n       ", " ");
    let ports = "(default: 8332, testnet: 18332, testnet4: 48332, signet: 38332, regtest: 18443)";
    assert!(help.contains(ports), "{help}");
    let rpc = page("rpc");
    for row in [
        "| real | 8332 |",
        "| testnet4 | 48332 |",
        "| signet | 38332 |",
        "| regtest | 18443 |",
    ] {
        assert!(rpc.contains(row), "{row}");
    }
}

/// The reader who copies the first command has read what it can cost.
#[test]
fn derived_what_can_cost_money_is_said_before_the_first_command() {
    for (name, warning) in [
        ("wallet", "## Before you pay"),
        ("mine", "## Before you mine"),
        ("rpc", "## Before you open it"),
    ] {
        let markdown = page(name);
        let first_command = markdown.find("```sh").unwrap();
        assert!(markdown[..first_command].contains(warning), "{name}.md");
    }
}

#[test]
fn neutral_an_option_is_read_wherever_it_stands() {
    let markdown = "Use `-prune=0`, or -this.\n\n```sh\naddress=$(bitcoin2050-cli -regtest getblockcount) -no\n```\n";
    let options = ["prune", "regtest"].map(str::to_owned);
    assert_eq!(options_of(markdown), BTreeSet::from(options));
    assert_eq!(
        commands_sent_by("a=$(bitcoin2050-cli -regtest getblockcount)"),
        ["getblockcount"]
    );
}
