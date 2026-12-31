// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The guide: its parts, its sections and their pages, as `SUMMARY.md` lists them.

use std::fs;
use std::path::Path;

use crate::error::BuildError;

/// The list of the pages, at the root of the guide.
pub const SUMMARY_FILE: &str = "SUMMARY.md";

/// How the two first lines of a page start, and how they end. A reader of the Markdown does not see
/// them.
const SEARCH_TITLE_START: &str = "<!-- title: ";
const DESCRIPTION_START: &str = "<!-- description: ";
const COMMENT_END: &str = " -->";

/// The spaces before a page of a section, in the summary.
const PAGE_INDENT: &str = "  ";

/// One line of the summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// What the menu shows.
    pub title: String,
    /// The Markdown file, from the root of the guide; `None` for a page still to write.
    pub source: Option<String>,
}

/// A library, or a page that stands alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Its first page.
    pub entry: Entry,
    /// The others.
    pub pages: Vec<Entry>,
}

/// Sections under one title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// `None` for the sections before the first title.
    pub title: Option<String>,
    /// In the order of the menu.
    pub sections: Vec<Section>,
}

/// The order of the guide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// In the order of the menu.
    pub parts: Vec<Part>,
}

/// A page, with where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// Its Markdown file, from the root of the guide.
    pub source: String,
    /// Its title in the menu.
    pub title: String,
    /// The section it belongs to, when it is not its first page.
    pub section_title: Option<String>,
    /// What a search engine shows, and what it reads under it.
    pub search_text: SearchText,
}

/// What a page says of itself to who does not see it yet: the words people type, where the title in
/// the menu only has to tell a page from its neighbours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchText {
    /// The title in the results of a search, and in the tab of a browser.
    pub title: String,
    /// The text under it.
    pub description: String,
}

impl Summary {
    /// Reads the text of `SUMMARY.md`. Its first title is that of the guide, and is left out.
    ///
    /// # Errors
    ///
    /// [`BuildError::SummaryLine`] for a line that is neither a title nor an entry.
    pub fn parse(text: &str) -> Result<Summary, BuildError> {
        let mut parts = Vec::new();
        for (position, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let unexpected = || BuildError::SummaryLine {
                line_number: position + 1,
                line: line.to_owned(),
            };
            if let Some(title) = line.strip_prefix("# ") {
                // The very first title is the guide's: the part it opens has none.
                let part_title = (!parts.is_empty()).then(|| title.to_owned());
                parts.push(Part {
                    title: part_title,
                    sections: Vec::new(),
                });
                continue;
            }
            let part = parts.last_mut().ok_or_else(unexpected)?;
            add_entry(part, line).ok_or_else(unexpected)?;
        }
        Ok(Summary { parts })
    }

    /// Every section, in the order of the menu.
    pub fn sections(&self) -> impl Iterator<Item = &Section> {
        self.parts.iter().flat_map(|part| &part.sections)
    }

    /// The pages already written, in the order of the menu, each with its search text.
    ///
    /// # Errors
    ///
    /// [`BuildError::File`] or [`BuildError::MissingSearchText`].
    pub fn read_pages(&self, guide_directory: &Path) -> Result<Vec<Page>, BuildError> {
        let mut pages = Vec::new();
        for section in self.sections() {
            let section_title = Some(section.entry.title.as_str());
            pages.extend(read_page(guide_directory, &section.entry, None)?);
            for entry in &section.pages {
                pages.extend(read_page(guide_directory, entry, section_title)?);
            }
        }
        Ok(pages)
    }
}

/// Adds the entry of `line` to `part`; `None` when the line is no entry.
fn add_entry(part: &mut Part, line: &str) -> Option<()> {
    if let Some(page_line) = line.strip_prefix(PAGE_INDENT) {
        let entry = parse_entry(page_line)?;
        part.sections.last_mut()?.pages.push(entry);
        return Some(());
    }
    part.sections.push(Section {
        entry: parse_entry(line)?,
        pages: Vec::new(),
    });
    Some(())
}

/// `- [title](file.md)`, or `- [title]()` for a page still to write.
fn parse_entry(line: &str) -> Option<Entry> {
    let inside_link = line.strip_prefix("- [")?.strip_suffix(')')?;
    let (title, source) = inside_link.split_once("](")?;
    Some(Entry {
        title: title.to_owned(),
        source: (!source.is_empty()).then(|| source.to_owned()),
    })
}

fn read_page(
    guide_directory: &Path,
    entry: &Entry,
    section_title: Option<&str>,
) -> Result<Option<Page>, BuildError> {
    let Some(source) = &entry.source else {
        return Ok(None);
    };
    let path = guide_directory.join(source);
    let markdown = fs::read_to_string(&path).map_err(BuildError::of_file(&path))?;
    let search_text =
        SearchText::of_page(&markdown).ok_or_else(|| BuildError::MissingSearchText {
            source: source.clone(),
        })?;
    Ok(Some(Page {
        source: source.clone(),
        title: entry.title.clone(),
        section_title: section_title.map(str::to_owned),
        search_text,
    }))
}

impl SearchText {
    /// The two comments a page starts with: its title, then its description.
    #[must_use]
    pub fn of_page(markdown: &str) -> Option<SearchText> {
        let mut lines = markdown.lines();
        let title = lines.next()?.strip_prefix(SEARCH_TITLE_START)?;
        let description = lines.next()?.strip_prefix(DESCRIPTION_START)?;
        Some(SearchText {
            title: title.strip_suffix(COMMENT_END)?.to_owned(),
            description: description.strip_suffix(COMMENT_END)?.to_owned(),
        })
    }
}
