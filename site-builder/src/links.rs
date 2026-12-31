// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The links of a generated page: relative, to the files mdBook writes. On the site they are
//! addresses from the root, so that a page can be moved into a directory of its own.

use crate::address::{address_of, resolve, source_of_generated_file};
use crate::error::BuildError;
use crate::html::attribute;

/// The attributes that hold a link. The two last ones are of the theme: what the search loads the
/// first time it is opened.
const LINK_ATTRIBUTES: [&str; 4] = ["href", "src", "data-search-library", "data-search-index"];

/// Where a link leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    /// Another site.
    Elsewhere,
    /// A page of the guide, and a heading of it.
    Page {
        /// The Markdown file of the page.
        source: String,
        /// The heading, without its `#`.
        fragment: Option<String>,
    },
    /// A file that is no page, from the root of the site.
    File {
        /// Its path.
        path: String,
    },
}

/// Where `link` leads, from the page written in `source`; `None` when it climbs above the root.
#[must_use]
pub fn target_of(source: &str, link: &str) -> Option<LinkTarget> {
    let is_elsewhere = link.contains("://") || link.starts_with("mailto:");
    if is_elsewhere {
        return Some(LinkTarget::Elsewhere);
    }
    let (link_path, fragment) = match link.split_once('#') {
        Some((link_path, fragment)) => (link_path, Some(fragment.to_owned())),
        None => (link, None),
    };
    if link_path.is_empty() {
        return Some(LinkTarget::Page {
            source: source.to_owned(),
            fragment,
        });
    }
    if let Some(path) = link_path.strip_prefix('/') {
        return Some(LinkTarget::File {
            path: path.to_owned(),
        });
    }
    let path = resolve(source, link_path)?;
    Some(match source_of_generated_file(&path) {
        Some(page_source) => LinkTarget::Page {
            source: page_source,
            fragment,
        },
        None => LinkTarget::File { path },
    })
}

/// The address `target` has on the site; `None` when it is not on it.
fn site_address(target: &LinkTarget) -> Option<String> {
    match target {
        LinkTarget::Elsewhere => None,
        LinkTarget::Page { source, fragment } => {
            let anchor = fragment
                .as_ref()
                .map_or_else(String::new, |heading| format!("#{heading}"));
            Some(format!("{}{anchor}", address_of(source)))
        }
        LinkTarget::File { path } => Some(format!("/{path}")),
    }
}

/// `tag`, of the page written in `source`, with the addresses of the site. Each target met is added
/// to `targets`.
///
/// # Errors
///
/// [`BuildError::BrokenLink`] for a link that climbs above the root of the guide.
pub fn with_site_links(
    source: &str,
    tag: &str,
    targets: &mut Vec<LinkTarget>,
) -> Result<String, BuildError> {
    let mut rewritten = tag.to_owned();
    for name in LINK_ATTRIBUTES {
        let Some(link) = attribute(tag, name) else {
            continue;
        };
        let target = target_of(source, link).ok_or_else(|| BuildError::BrokenLink {
            source: source.to_owned(),
            target: link.to_owned(),
        })?;
        // A heading of the same page keeps its short link: `#install`.
        if let Some(address) = site_address(&target).filter(|_| !link.starts_with('#')) {
            let before = format!(" {name}=\"{link}\"");
            let after = format!(" {name}=\"{address}\"");
            rewritten = rewritten.replacen(&before, &after, 1);
        }
        targets.push(target);
    }
    Ok(rewritten)
}
