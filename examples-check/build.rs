// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Finds every page of the guide and every example in it, so that a page added to the guide is
//! checked without a line to add here:
//!
//! - `pages.rs` gives each page to the doctests, which run its examples as they are;
//! - `<section>_<page>_<number>.rs` holds each example alone, for the tests that call its functions
//!   with bad data (`tests/bad_data`). They test what a reader copies, not a copy of it;
//! - `c/<section>_<page>_<number>.c` holds each example in C, which `tests/c_examples.rs` compiles.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const GUIDE_DIRECTORY: &str = "../guide";
/// What opens an example in Rust, compiled and run or only compiled.
const RUST_FENCES: [&str; 2] = ["```rust", "```rust,no_run"];
const C_FENCES: [&str; 1] = ["```c"];
const CLOSING_FENCE: &str = "```";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed={GUIDE_DIRECTORY}");
    println!("cargo::rerun-if-changed=build.rs");
    let guide = fs::canonicalize(GUIDE_DIRECTORY)?;
    let output = PathBuf::from(std::env::var("OUT_DIR")?);
    let mut pages = Vec::new();
    find_pages(&guide, &mut pages)?;
    pages.sort();

    // Emptied first: an example taken out of a page would be compiled for ever.
    let c_output = output.join("c");
    if c_output.exists() {
        fs::remove_dir_all(&c_output)?;
    }
    fs::create_dir_all(&c_output)?;

    let mut modules = Vec::new();
    for page in &pages {
        let name = name_of(page.strip_prefix(&guide)?);
        // Its text form, quoted: a string of Rust.
        let path = format!(
            "{:?}",
            page.to_str().ok_or("a page whose path is not UTF-8")?
        );
        modules.push(format!(
            "#[doc = include_str!({path})]\npub mod page_{name} {{}}\n"
        ));
        let markdown = fs::read_to_string(page)?;
        write_examples(&output, &name, "rs", &examples_in(&markdown, &RUST_FENCES))?;
        write_examples(&c_output, &name, "c", &examples_in(&markdown, &C_FENCES))?;
    }
    fs::write(output.join("pages.rs"), modules.concat())?;
    Ok(())
}

fn find_pages(directory: &Path, pages: &mut Vec<PathBuf>) -> io::Result<()> {
    for listed in fs::read_dir(directory)? {
        let path = listed?.path();
        if path.is_dir() {
            find_pages(&path, pages)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    Ok(())
}

/// Writes the examples of a page, each in a file of its own, numbered from 1.
fn write_examples(
    directory: &Path,
    page_name: &str,
    extension: &str,
    examples: &[String],
) -> io::Result<()> {
    for (number, example) in (1..).zip(examples) {
        let file_name = format!("{page_name}_{number}.{extension}");
        fs::write(directory.join(file_name), example)?;
    }
    Ok(())
}

/// The examples of a page that one of `opening_fences` opens, in order.
fn examples_in(markdown: &str, opening_fences: &[&str]) -> Vec<String> {
    let mut examples = Vec::new();
    let mut open_example: Option<String> = None;
    for line in markdown.lines() {
        match open_example.take() {
            Some(example) if line == CLOSING_FENCE => examples.push(example),
            Some(example) => open_example = Some(example + line + "\n"),
            None if opening_fences.contains(&line) => open_example = Some(String::new()),
            None => {}
        }
    }
    examples
}

/// `script/what-to-sign.md` becomes `script_what_to_sign`: the name a failing example shows.
fn name_of(page: &Path) -> String {
    let name: String = page
        .with_extension("")
        .to_string_lossy()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect();
    name.to_lowercase()
}
