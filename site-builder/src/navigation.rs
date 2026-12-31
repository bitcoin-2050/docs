// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The menu of each page, and the pages before and after it.
//!
//! The menu is written in the page, open at the section the reader is in: it needs no script, and
//! a search engine follows it.

use std::fmt::Write as _;

use crate::address::address_of;
use crate::guide::{Entry, Page, Section, Summary};
use crate::html::escape;

/// The menu of the page written in `current_source`.
#[must_use]
pub fn menu_of(summary: &Summary, current_source: &str) -> String {
    let mut html = String::new();
    for part in &summary.parts {
        if let Some(title) = &part.title {
            push_line(&mut html, &format!("<h2>{}</h2>", escape(title)));
        }
        push_line(&mut html, "<ul>");
        for section in &part.sections {
            push_section(&mut html, section, current_source);
        }
        push_line(&mut html, "</ul>");
    }
    html
}

fn push_line(html: &mut String, line: &str) {
    html.push_str(line);
    html.push('\n');
}

/// The section, and its pages when the reader is in one of them.
fn push_section(html: &mut String, section: &Section, current_source: &str) {
    let link = link_of(&section.entry, current_source);
    if !contains(section, current_source) || section.pages.is_empty() {
        push_line(html, &format!("<li>{link}</li>"));
        return;
    }
    push_line(html, &format!("<li class=\"open\">{link}<ul>"));
    for entry in &section.pages {
        push_line(
            html,
            &format!("<li>{}</li>", link_of(entry, current_source)),
        );
    }
    push_line(html, "</ul></li>");
}

fn contains(section: &Section, source: &str) -> bool {
    std::iter::once(&section.entry)
        .chain(&section.pages)
        .any(|entry| entry.source.as_deref() == Some(source))
}

fn link_of(entry: &Entry, current_source: &str) -> String {
    let title = escape(&entry.title);
    let Some(source) = &entry.source else {
        return format!("<span class=\"planned\">{title}</span>");
    };
    let address = address_of(source);
    if source == current_source {
        return format!("<a href=\"{address}\" aria-current=\"page\">{title}</a>");
    }
    format!("<a href=\"{address}\">{title}</a>")
}

/// The links to the page before and to the page after the one at `position` of `pages`.
#[must_use]
pub fn neighbours_of(pages: &[Page], position: usize) -> String {
    let before = position.checked_sub(1).and_then(|index| pages.get(index));
    let after = position.checked_add(1).and_then(|index| pages.get(index));
    let mut html = String::new();
    for (neighbour, relation, label) in [(before, "prev", "Before"), (after, "next", "Next")] {
        let Some(page) = neighbour else {
            continue;
        };
        // Writing to a `String` cannot fail.
        let _written = write!(
            html,
            "<a rel=\"{relation}\" href=\"{}\"><span>{label}</span>{}</a>",
            address_of(&page.source),
            escape(&title_with_section(page))
        );
    }
    html
}

/// `Errors` says nothing outside of its section: `script: Errors` does.
fn title_with_section(page: &Page) -> String {
    match &page.section_title {
        Some(section_title) => format!("{section_title}: {}", page.title),
        None => page.title.clone(),
    }
}
