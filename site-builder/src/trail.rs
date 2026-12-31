// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Where a page is: the documentation, its section, the page. The reader sees it at the top, and
//! search engines read it in the structured data: both come from here.

use crate::address::address_of;
use crate::guide::{Page, Section, Summary};
use crate::html::escape;

/// The name of the first step.
const ROOT_NAME: &str = "Documentation";
/// The page of the first step.
const ROOT_SOURCE: &str = "README.md";

/// One step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// What the reader sees.
    pub name: String,
    /// Its address, from the root of the site.
    pub address: String,
}

/// The steps that lead to `page`, itself included. None for the first page, which is the root.
#[must_use]
pub fn trail_of(summary: &Summary, page: &Page) -> Vec<Step> {
    if page.source == ROOT_SOURCE {
        return Vec::new();
    }
    let step = |name: &str, source: &str| Step {
        name: name.to_owned(),
        address: address_of(source),
    };
    let mut steps = vec![step(ROOT_NAME, ROOT_SOURCE)];
    let section = page
        .section_title
        .as_ref()
        .and_then(|_| section_of(summary, &page.source));
    if let Some(entry) = section.map(|found| &found.entry)
        && let Some(source) = &entry.source
    {
        steps.push(step(&entry.title, source));
    }
    steps.push(step(&page.title, &page.source));
    steps
}

fn section_of<'summary>(summary: &'summary Summary, source: &str) -> Option<&'summary Section> {
    summary.sections().find(|section| {
        section
            .pages
            .iter()
            .any(|entry| entry.source.as_deref() == Some(source))
    })
}

/// The steps as the reader sees them: links, but for the page itself.
#[must_use]
pub fn visible_trail(steps: &[Step]) -> String {
    let Some((current, before)) = steps.split_last() else {
        return String::new();
    };
    let mut html = String::from("<nav class=\"trail\" aria-label=\"Where you are\"><ol>");
    for step in before {
        html.push_str("<li><a href=\"");
        html.push_str(&step.address);
        html.push_str("\">");
        html.push_str(&escape(&step.name));
        html.push_str("</a></li>");
    }
    html.push_str("<li aria-current=\"page\">");
    html.push_str(&escape(&current.name));
    html.push_str("</li></ol></nav>");
    html
}
