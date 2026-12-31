// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The tables, the numbers and the promises of the section `private-line`, compared with the crate and its README: a
//! table goes stale in silence, and an example does not.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test code: a failing unwrap or index is the test failure, with its location"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::thread;

use bitcoin2050_private_line::{
    BYTES_OF_AN_EXCHANGE, CallError, Caller, Door, KeyFileProblem, MOST_BYTES, MOST_CALLS,
    MOST_CALLS_OF_ONE, MOST_STRANGERS, MOST_WORD_BYTES, OwnKey, Person, read_person,
};
use bitcoin2050_shrincs::{FxmssStructure, TreeShape, generate_keys};

const SECTION: &str = "../guide/private-line";
const CRATE: &str = "../../crates/private-line";

fn page(name: &str) -> String {
    fs::read_to_string(format!("{SECTION}/{name}")).unwrap()
}

fn file_of_the_crate(name: &str) -> String {
    fs::read_to_string(format!("{CRATE}/{name}")).unwrap()
}

fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter_map(|line| line.strip_prefix("| ")?.strip_suffix(" |"))
        .map(|row| row.split(" | ").collect())
}

/// The rows of the tables whose first column has this title, by the name in this column.
fn explained<'page>(text: &'page str, title: &str) -> BTreeMap<&'page str, Vec<&'page str>> {
    let mut explained = BTreeMap::new();
    for table in text.split("\n\n") {
        if table.starts_with(&format!("| `{title}` |")) {
            // After the titles and the line under them.
            for cells in rows(table).skip(2) {
                let name = cells[0].trim_matches('`');
                assert!(explained.insert(name, cells).is_none(), "{name} twice");
            }
        }
    }
    explained
}

/// The variants of an `enum`, as the source of the crate declares them.
fn variants_of(name: &str) -> BTreeSet<String> {
    let source = file_of_the_crate("src/error.rs");
    let (_, after_name) = source.split_once(&format!("pub enum {name} {{\n")).unwrap();
    let (body, _) = after_name.split_once("\n}\n").unwrap();
    body.lines()
        .filter_map(|line| line.strip_prefix("    "))
        .filter(|line| line.starts_with(|first: char| first.is_ascii_uppercase()))
        .filter_map(|line| line.split([',', '(', ' ']).next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn passing_every_error_is_explained_once_and_no_other() {
    let page = page("errors.md");
    for name in ["CallError", "KeyFileProblem"] {
        let shown: BTreeSet<String> = explained(&page, name)
            .into_keys()
            .map(str::to_owned)
            .collect();
        assert_eq!(shown, variants_of(name));
    }
}

/// One of each error that somebody who calls may get.
fn errors_of_a_caller() -> Vec<CallError> {
    let words = || "how many".to_owned();
    // The crate alone makes this one: here, of a file that is there and holds no key.
    let of_a_file = read_person("README.md").unwrap_err();
    assert_eq!(of_a_file.problem, KeyFileProblem::NotAKey);
    vec![
        CallError::SomebodyElse,
        CallError::WelcomeChanged,
        CallError::Refused,
        CallError::AnotherDay,
        CallError::HungUpAtTheDoor,
        CallError::KeysNotReady,
        CallError::NotOurs,
        CallError::AnotherVersion(2),
        CallError::NoAddress {
            address: words(),
            kind: ErrorKind::NotFound,
        },
        CallError::Declined(words()),
        CallError::AnotherWord {
            heard: words(),
            expected: words(),
        },
        CallError::Silence,
        CallError::HungUp,
        CallError::NotAllHeard { messages: 1 },
        CallError::Cut,
        CallError::Changed,
        CallError::Stream(ErrorKind::Other),
        CallError::TooLong { bytes: usize::MAX },
        CallError::KeyFile(of_a_file),
        CallError::NoRandomness,
        CallError::BadSignature,
    ]
}

/// An order is said again, or not, on the word of this column.
#[test]
fn breaking_no_error_is_said_to_leave_no_doubt_when_there_is_one() {
    let page = page("errors.md");
    let shown: BTreeMap<&str, &str> = explained(&page, "CallError")
        .into_iter()
        .filter(|(_, cells)| cells.len() == 4)
        .map(|(name, cells)| (name, cells[2]))
        .collect();
    let errors = errors_of_a_caller();
    assert_eq!(shown.len(), errors.len());
    for error in errors {
        let written = format!("{error:?}");
        let name = written.split(['(', ' ']).next().unwrap();
        let answer = format!("`{}`", error.may_have_been_heard());
        assert_eq!(shown.get(name), Some(&answer.as_str()), "{name}");
    }
}

/// The tables of the README under this heading, line by line.
fn table_lines_under<'text>(text: &'text str, heading: &str) -> Vec<&'text str> {
    let (_, after) = text.split_once(&format!("\n{heading}\n")).unwrap();
    let part = after.split("\n## ").next().unwrap();
    part.lines().filter(|line| line.starts_with('|')).collect()
}

#[test]
fn derived_the_speeds_and_the_promises_are_those_of_the_readme() {
    let readme = file_of_the_crate("README.md");
    for (name, heading) in [
        ("speed.md", "## How fast"),
        ("safety.md", "## Who gets what"),
    ] {
        let of_the_readme = table_lines_under(&readme, heading);
        assert_ne!(of_the_readme, [] as [&str; 0]);
        let page = page(name);
        let shown: Vec<&str> = page.lines().filter(|line| line.starts_with('|')).collect();
        assert_eq!(shown, of_the_readme, "{name}");
    }
}

/// The words of `text`, one space between two of them, without the marks of Markdown.
fn words_of(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").replace("**", "")
}

/// What the README says of a quantum computer, and the page in the same words.
const SAID_OF_QUANTUM_COMPUTERS: [&str; 5] = [
    "somebody must break both, or take the secrets from one of the two computers during the call",
    "A quantum computer large enough would break",
    "These signatures rest on SHA-256 alone, and nobody knows how a quantum computer would forge one",
    "they could take a place from then on, and would not open the calls of before",
    "It is young: that is why X25519 stands beside it",
];
/// What nobody has shown of any encryption.
const TOO_MUCH: [&str; 6] = [
    "unbreakable",
    "quantum-safe",
    "quantum safe",
    "quantum-proof",
    "quantum proof",
    "impossible to break",
];

#[test]
fn derived_the_page_on_quantum_computers_says_what_the_readme_says() {
    let readme = words_of(&file_of_the_crate("README.md"));
    let page = words_of(&page("quantum-computers.md"));
    for sentence in SAID_OF_QUANTUM_COMPUTERS {
        assert!(readme.contains(sentence), "the README: {sentence}");
        assert!(page.contains(sentence), "the page: {sentence}");
    }
}

#[test]
fn breaking_no_page_promises_what_nobody_has_shown() {
    for listed in fs::read_dir(SECTION).unwrap() {
        let path = listed.unwrap().path();
        let text = words_of(&fs::read_to_string(&path).unwrap()).to_lowercase();
        for promise in TOO_MUCH {
            assert!(!text.contains(promise), "{}: {promise}", path.display());
        }
    }
}

/// `1048576` is written `1,048,576`.
fn with_commas(number: usize) -> String {
    let digits = number.to_string();
    let mut written = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            written.push(',');
        }
        written.push(digit);
    }
    written
}

#[test]
fn derived_the_numbers_of_the_pages_are_those_of_the_crate() {
    let numbers = [
        ("how-it-works.md", BYTES_OF_AN_EXCHANGE),
        ("how-it-works.md", MOST_BYTES),
        ("how-it-works.md", MOST_WORD_BYTES),
        ("how-long-to-wait.md", BYTES_OF_AN_EXCHANGE),
        ("README.md", MOST_WORD_BYTES),
    ];
    for (name, number) in numbers {
        assert!(
            page(name).contains(&with_commas(number)),
            "{name}: {number}"
        );
    }
    let page = page("who-may-call.md");
    let places: Vec<(&str, &str)> = rows(&page)
        .filter(|cells| cells.len() == 3 && cells[2].starts_with('`'))
        .map(|cells| (cells[2].trim_matches('`'), cells[1]))
        .collect();
    let of_the_crate = [
        ("most_calls", MOST_CALLS.to_string()),
        ("most_calls_of_one", MOST_CALLS_OF_ONE.to_string()),
        ("most_strangers", MOST_STRANGERS.to_string()),
    ];
    let of_the_crate = of_the_crate
        .each_ref()
        .map(|(name, count)| (*name, count.as_str()));
    assert_eq!(places, of_the_crate);
}

/// A line that remembers how long each message was.
struct Weighed {
    stream: UnixStream,
    lengths: Vec<usize>,
}

impl Read for Weighed {
    fn read(&mut self, room: &mut [u8]) -> io::Result<usize> {
        self.stream.read(room)
    }
}

impl Write for Weighed {
    fn write(&mut self, message: &[u8]) -> io::Result<usize> {
        self.stream.write_all(message)?;
        self.lengths.push(message.len());
        Ok(message.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// A key that this test alone has.
fn key_of(number: u8) -> OwnKey {
    let structure = FxmssStructure::new(TreeShape::Unbalanced, u8::MAX).unwrap();
    OwnKey::in_memory(generate_keys(&[number; 48], structure))
}

fn person(name: &str, key: &OwnKey) -> Person {
    Person {
        name: name.to_owned(),
        key: *key.public_key(),
    }
}

#[test]
fn derived_the_messages_that_open_a_call_have_the_sizes_of_the_page() {
    let (key_of_ana, key_of_the_server) = (key_of(1), key_of(2));
    let ana = person("ana", &key_of_ana);
    let server = person("server", &key_of_the_server);
    let door = Door::new("sizes v1", key_of_the_server, vec![ana]).unwrap();
    let caller = Caller::new("sizes v1", key_of_ana);
    let (hers, theirs) = UnixStream::pair().unwrap();
    let weighed = |stream| Weighed {
        stream,
        lengths: Vec::new(),
    };
    let (of_ana, of_the_server) = thread::scope(|scope| {
        let answers = scope.spawn(|| door.let_in_on(weighed(theirs)).unwrap().hang_up().unwrap());
        let line = caller.call_on(weighed(hers), &server).unwrap();
        (
            line.hang_up().unwrap().lengths,
            answers.join().unwrap().lengths,
        )
    });
    let measured = [of_ana[0], of_the_server[0], of_ana[1]];
    let together = measured.iter().sum::<usize>();

    let page = page("how-it-works.md");
    let (_, table) = page.split_once("| Message | Bytes |\n").unwrap();
    let table = table.split("\n\n").next().unwrap();
    let shown: Vec<&str> = rows(table).skip(1).map(|cells| cells[1]).collect();
    let expected = [measured[0], measured[1], measured[2], together].map(with_commas);
    assert_eq!(shown, expected);
}
