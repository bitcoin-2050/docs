// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! What every page must have before the site is written. The checks read the finished HTML as a
//! search engine does, without running a script, and compare what the page says in one place with
//! what it says in another.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::address::{SITE_ORIGIN, canonical_address_of};
use crate::error::BuildError;
use crate::guide::Page;
use crate::html::{Piece, attribute, pieces, unescape};
use crate::structured_data::{DATA_TYPE, LANGUAGE};

/// The characters of a title: fewer say nothing, more are cut in the results of a search.
const TITLE_LENGTHS: std::ops::RangeInclusive<usize> = 25..=65;
/// The same for a description.
const DESCRIPTION_LENGTHS: std::ops::RangeInclusive<usize> = 100..=160;
/// The least text a page must show without its menu, its header and its scripts.
const SHORTEST_ARTICLE_CHARACTERS: usize = 300;

/// Checks the titles and the descriptions of `pages` together: each says something, fits, and is
/// that of one page only.
///
/// # Errors
///
/// [`BuildError::SearchTextLength`] or [`BuildError::SearchTextTwice`].
pub fn check_search_texts(pages: &[Page]) -> Result<(), BuildError> {
    let mut seen = BTreeSet::new();
    for page in pages {
        let title = &page.search_text.title;
        let description = &page.search_text.description;
        for (text, lengths) in [(title, TITLE_LENGTHS), (description, DESCRIPTION_LENGTHS)] {
            let length = text.chars().count();
            if !lengths.contains(&length) {
                return Err(BuildError::SearchTextLength {
                    source: page.source.clone(),
                    text: text.clone(),
                    length,
                });
            }
            if !seen.insert(text) {
                return Err(BuildError::SearchTextTwice {
                    source: page.source.clone(),
                    text: text.clone(),
                });
            }
        }
    }
    Ok(())
}

/// Checks the finished `html` of `page`.
///
/// # Errors
///
/// [`BuildError::UnexpectedPage`], which names what is missing.
pub fn check_page(page: &Page, html: &str) -> Result<(), BuildError> {
    let read = ReadPage::from_html(html);
    let data: Option<Value> = serde_json::from_str(&read.structured_data).ok();
    let conditions = [
        (
            read.title_count == 1 && read.title == page.search_text.title,
            "title of its own",
        ),
        (
            read.description == page.search_text.description,
            "description of its own",
        ),
        (
            read.canonical_address == canonical_address_of(&page.source),
            "canonical address",
        ),
        (read.main_heading_count == 1, "single main heading"),
        (
            read.article_characters >= SHORTEST_ARTICLE_CHARACTERS,
            "text that shows without a script",
        ),
        (data.is_some(), "structured data that reads"),
        (
            data.as_ref().is_some_and(|value| describes(value, &read)),
            "article data equal to what it shows",
        ),
        (
            data.as_ref().map(structured_trail) == Some(read.trail_with_addresses()),
            "trail data equal to the trail it shows",
        ),
    ];
    for (is_met, missing) in conditions {
        if !is_met {
            return Err(BuildError::UnexpectedPage {
                source: page.source.clone(),
                missing,
            });
        }
    }
    Ok(())
}

/// The object of type `kind` in the graph of `data`.
fn object_of<'data>(data: &'data Value, kind: &str) -> Option<&'data Value> {
    data.get("@graph")?
        .as_array()?
        .iter()
        .find(|object| text_of(object, "@type") == kind)
}

/// The text of the field `name` of `object`; empty when it has none.
fn text_of<'data>(object: &'data Value, name: &str) -> &'data str {
    object.get(name).and_then(Value::as_str).unwrap_or_default()
}

/// Whether the article of `data` has the title, the description, the address and the language of
/// the page.
fn describes(data: &Value, read: &ReadPage) -> bool {
    let Some(article) = object_of(data, "TechArticle") else {
        return false;
    };
    text_of(article, "headline") == read.title
        && text_of(article, "description") == read.description
        && text_of(article, "url") == read.canonical_address
        && text_of(article, "inLanguage") == LANGUAGE
}

/// The names and the addresses of the trail in the structured data; none when it holds no trail.
fn structured_trail(data: &Value) -> Vec<(String, String)> {
    object_of(data, "BreadcrumbList")
        .and_then(|list| list.get("itemListElement"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|step| {
            let name = text_of(step, "name").to_owned();
            (name, text_of(step, "item").to_owned())
        })
        .collect()
}

/// The part of the page a text is in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Place {
    #[default]
    Elsewhere,
    Title,
    StructuredData,
    Trail,
    Article,
}

impl Place {
    /// Where the text after `tag` is, if `tag` changes it.
    fn after(tag: &str) -> Option<Place> {
        if tag.starts_with("<script") {
            let holds_data = attribute(tag, "type") == Some(DATA_TYPE);
            return Some(if holds_data {
                Place::StructuredData
            } else {
                Place::Elsewhere
            });
        }
        match tag {
            "<title>" => Some(Place::Title),
            "<article>" => Some(Place::Article),
            "</title>" | "</script>" | "</article>" | "</nav>" => Some(Place::Elsewhere),
            _ if tag.starts_with("<nav class=\"trail\"") => Some(Place::Trail),
            _ => None,
        }
    }
}

/// What a page shows and says, read from its HTML.
#[derive(Debug, Default)]
struct ReadPage {
    title_count: usize,
    title: String,
    main_heading_count: usize,
    description: String,
    canonical_address: String,
    article_characters: usize,
    /// The steps the reader sees: a name, and an address but for the page itself.
    trail: Vec<(String, Option<String>)>,
    structured_data: String,
}

impl ReadPage {
    fn from_html(html: &str) -> ReadPage {
        let mut read = ReadPage::default();
        let mut place = Place::Elsewhere;
        for piece in pieces(html) {
            match piece {
                Piece::Comment(_) => {}
                Piece::Tag(tag) => {
                    place = Place::after(tag).unwrap_or(place);
                    read.read_tag(tag, place);
                }
                Piece::Text(text) => read.read_text(&unescape(text), place),
            }
        }
        read
    }

    fn read_tag(&mut self, tag: &str, place: Place) {
        let value_of = |name| unescape(attribute(tag, name).unwrap_or_default());
        if tag == "<title>" {
            self.title_count += 1;
        } else if tag.starts_with("<h1") {
            self.main_heading_count += 1;
        } else if tag.starts_with("<meta name=\"description\"") {
            self.description = value_of("content");
        } else if tag.starts_with("<link rel=\"canonical\"") {
            self.canonical_address = value_of("href");
        } else if place == Place::Trail {
            self.read_trail_tag(tag);
        }
    }

    fn read_trail_tag(&mut self, tag: &str) {
        if tag.starts_with("<li") {
            self.trail.push((String::new(), None));
        } else if tag.starts_with("<a")
            && let Some((_, address)) = self.trail.last_mut()
        {
            *address = attribute(tag, "href").map(|path| format!("{SITE_ORIGIN}{path}"));
        }
    }

    fn read_text(&mut self, text: &str, place: Place) {
        match place {
            Place::Elsewhere => {}
            Place::Title => self.title.push_str(text),
            Place::StructuredData => self.structured_data.push_str(text),
            Place::Trail => {
                if let Some((name, _)) = self.trail.last_mut() {
                    name.push_str(text);
                }
            }
            Place::Article => {
                self.article_characters +=
                    text.chars().filter(|each| !each.is_whitespace()).count();
            }
        }
    }

    /// The trail with an address for each step: that of the page for the last one.
    fn trail_with_addresses(&self) -> Vec<(String, String)> {
        self.trail
            .iter()
            .map(|(name, address)| {
                let own_address = || self.canonical_address.clone();
                (name.clone(), address.clone().unwrap_or_else(own_address))
            })
            .collect()
    }
}
