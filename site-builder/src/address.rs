// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The address of each page. The READMEs of the libraries lead to them, and so do other sites:
//! once published, an address never changes.
//!
//! | Source | Address |
//! | --- | --- |
//! | `README.md` | `/` |
//! | `script/README.md` | `/script/` |
//! | `script/errors.md` | `/script/errors/` |
//!
//! Every page is an `index.html` in a directory of its own, so that no address shows how the site
//! is made.

/// Where the site is served.
pub const SITE_ORIGIN: &str = "https://docs.bitcoin2050.org";

/// The source file that speaks for its directory.
const DIRECTORY_SOURCE: &str = "README.md";

/// The address of the page written in `source`, from the root of the site.
#[must_use]
pub fn address_of(source: &str) -> String {
    let directory = match source.strip_suffix(DIRECTORY_SOURCE) {
        Some(directory) => directory.trim_end_matches('/'),
        None => source.trim_end_matches(".md"),
    };
    if directory.is_empty() {
        return "/".to_owned();
    }
    format!("/{directory}/")
}

/// The whole address of the page written in `source`, with the origin.
#[must_use]
pub fn canonical_address_of(source: &str) -> String {
    format!("{SITE_ORIGIN}{}", address_of(source))
}

/// The file of the site that holds the page, from the root of the site.
#[must_use]
pub fn site_file_of(source: &str) -> String {
    let address = address_of(source);
    format!("{}index.html", address.trim_start_matches('/'))
}

/// The file mdBook writes for the page, from the root of its output.
#[must_use]
pub fn generated_file_of(source: &str) -> String {
    match source.strip_suffix(DIRECTORY_SOURCE) {
        Some(directory) => format!("{directory}index.html"),
        None => format!("{}.html", source.trim_end_matches(".md")),
    }
}

/// The source of the page that mdBook writes in `generated_file`. mdBook names a directory's page
/// `index.html`, but leaves `README.html` in the links that lead to it.
#[must_use]
pub fn source_of_generated_file(generated_file: &str) -> Option<String> {
    let stem = generated_file.strip_suffix(".html")?;
    let (directory, name) = match stem.rsplit_once('/') {
        Some((directory, name)) => (format!("{directory}/"), name),
        None => (String::new(), stem),
    };
    if name == "index" || name == "README" {
        return Some(format!("{directory}{DIRECTORY_SOURCE}"));
    }
    Some(format!("{stem}.md"))
}

/// `relative_path` read from the directory of `source`, from the root of the guide. `None` when it
/// climbs above the root.
#[must_use]
pub fn resolve(source: &str, relative_path: &str) -> Option<String> {
    let mut parts: Vec<&str> = source.split('/').collect();
    parts.pop();
    for part in relative_path.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}
