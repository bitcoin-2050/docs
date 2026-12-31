// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! `SUMMARY.md`: the order of the guide, and what is refused in it.

use bitcoin2050_docs_site_builder::error::BuildError;
use bitcoin2050_docs_site_builder::guide::{SearchText, Summary};

const SUMMARY: &str = "\
# The guide

- [Introduction](README.md)

# Blocks

- [script](script/README.md)
  - [Errors](script/errors.md)
- [later]()
";

#[test]
fn passing_parts_sections_and_pages_are_read_in_order() {
    let summary = Summary::parse(SUMMARY).unwrap();
    assert_eq!(summary.parts.len(), 2);
    assert_eq!(summary.parts[0].title, None);
    assert_eq!(summary.parts[1].title.as_deref(), Some("Blocks"));
    let titles: Vec<&str> = summary
        .sections()
        .map(|section| section.entry.title.as_str())
        .collect();
    assert_eq!(titles, ["Introduction", "script", "later"]);
    let script = &summary.parts[1].sections[0];
    assert_eq!(script.pages[0].source.as_deref(), Some("script/errors.md"));
}

#[test]
fn breaking_a_line_that_is_no_entry_is_named() {
    let error = Summary::parse("# Guide\n\n- script/README.md\n").unwrap_err();
    assert_eq!(
        error.to_string(),
        "SUMMARY.md, line 3: neither a title nor an entry: - script/README.md"
    );
    let page_without_section = Summary::parse("# Guide\n  - [Errors](errors.md)\n");
    assert!(matches!(
        page_without_section,
        Err(BuildError::SummaryLine { line_number: 2, .. })
    ));
}

#[test]
fn neutral_empty_lines_change_nothing() {
    let without_empty_lines = SUMMARY.replace("\n\n", "\n");
    assert_eq!(
        Summary::parse(&without_empty_lines).unwrap(),
        Summary::parse(SUMMARY).unwrap()
    );
}

#[test]
fn inverse_a_page_to_write_has_a_title_and_no_source() {
    let summary = Summary::parse(SUMMARY).unwrap();
    let later = &summary.parts[1].sections[1].entry;
    assert_eq!(later.title, "later");
    assert_eq!(later.source, None);
}

#[test]
fn derived_the_search_text_is_that_of_the_two_first_lines_in_order() {
    let title = "<!-- title: One. -->";
    let description = "<!-- description: Two. -->";
    let read = SearchText::of_page(&format!("{title}\n{description}\n# T\n")).unwrap();
    assert_eq!(
        (read.title.as_str(), read.description.as_str()),
        ("One.", "Two.")
    );
    assert_eq!(
        SearchText::of_page(&format!("{description}\n{title}\n# T\n")),
        None
    );
    assert_eq!(
        SearchText::of_page(&format!("# T\n{title}\n{description}\n")),
        None
    );
}
