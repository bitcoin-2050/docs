// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Why the site cannot be built.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// Why the site cannot be built.
#[derive(Debug)]
pub enum BuildError {
    /// A file or a directory could not be read or written.
    File {
        /// Which one.
        path: PathBuf,
        /// What the system answered.
        source: io::Error,
    },
    /// A line of `SUMMARY.md` is no title, no entry and not empty.
    SummaryLine {
        /// Its number, from 1.
        line_number: usize,
        /// The line.
        line: String,
    },
    /// A page does not start with `<!-- title: ... -->`, then `<!-- description: ... -->`.
    MissingSearchText {
        /// The page.
        source: String,
    },
    /// A title or a description is too short to say something, or longer than what is shown.
    SearchTextLength {
        /// The page.
        source: String,
        /// The text.
        text: String,
        /// Its characters.
        length: usize,
    },
    /// Two pages have the same title, or the same description.
    SearchTextTwice {
        /// The second page.
        source: String,
        /// The text.
        text: String,
    },
    /// A link leads to no page of the guide, and to no file of the theme.
    BrokenLink {
        /// The page that holds it.
        source: String,
        /// Where it leads.
        target: String,
    },
    /// A link leads to a heading that its page does not have.
    BrokenFragment {
        /// The page that holds it.
        source: String,
        /// Where it leads.
        target: String,
    },
    /// The site would replace a directory that holds something else.
    NotASite {
        /// The directory.
        path: PathBuf,
    },
    /// A page lacks something, or says one thing in a place and another thing elsewhere.
    UnexpectedPage {
        /// The page.
        source: String,
        /// What was looked for.
        missing: &'static str,
    },
}

impl BuildError {
    /// The error of a call on the file at `path`.
    pub fn of_file(path: &Path) -> impl FnOnce(io::Error) -> BuildError {
        let path = path.to_path_buf();
        move |source| BuildError::File { path, source }
    }
}

impl fmt::Display for BuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::File { path, source } => {
                write!(formatter, "{}: {source}", path.display())
            }
            BuildError::SummaryLine { line_number, line } => write!(
                formatter,
                "SUMMARY.md, line {line_number}: neither a title nor an entry: {line}"
            ),
            BuildError::MissingSearchText { source } => write!(
                formatter,
                "{source}: must start with <!-- title: ... -->, then <!-- description: ... -->"
            ),
            BuildError::SearchTextLength {
                source,
                text,
                length,
            } => write!(
                formatter,
                "{source}: {length} characters is too short or too long: {text}"
            ),
            BuildError::SearchTextTwice { source, text } => {
                write!(formatter, "{source}: another page already says: {text}")
            }
            BuildError::BrokenLink { source, target } => {
                write!(
                    formatter,
                    "{source}: a link leads to {target}, which is nothing"
                )
            }
            BuildError::BrokenFragment { source, target } => write!(
                formatter,
                "{source}: a link leads to {target}, but that page has no such heading"
            ),
            BuildError::NotASite { path } => write!(
                formatter,
                "{}: not empty, and not a site made before: nothing is removed",
                path.display()
            ),
            BuildError::UnexpectedPage { source, missing } => {
                write!(formatter, "{source}: the page has no {missing}")
            }
        }
    }
}

impl std::error::Error for BuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BuildError::File { source, .. } => Some(source),
            BuildError::SummaryLine { .. }
            | BuildError::MissingSearchText { .. }
            | BuildError::SearchTextLength { .. }
            | BuildError::SearchTextTwice { .. }
            | BuildError::BrokenLink { .. }
            | BuildError::BrokenFragment { .. }
            | BuildError::NotASite { .. }
            | BuildError::UnexpectedPage { .. } => None,
        }
    }
}
