// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The little HTML this program needs: to walk through the tags of a page, and to write text.
//!
//! The pages come from mdBook and from the theme beside this program. In their text a `<` is always
//! written `&lt;`, so each `<` met opens a tag or a comment.

const COMMENT_START: &str = "<!--";
const COMMENT_END: &str = "-->";

/// A piece of a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece<'html> {
    /// From `<` to `>`.
    Tag(&'html str),
    /// From `<!--` to `-->`.
    Comment(&'html str),
    /// What is between two tags.
    Text(&'html str),
}

/// The pieces of `html`, in order. Put side by side they give it back.
#[must_use]
pub fn pieces(html: &str) -> Vec<Piece<'_>> {
    let mut found = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        let piece = next_piece(rest);
        let (Piece::Tag(text) | Piece::Comment(text) | Piece::Text(text)) = piece;
        rest = rest.get(text.len()..).unwrap_or_default();
        found.push(piece);
    }
    found
}

/// The first piece of a text that is not empty.
fn next_piece(html: &str) -> Piece<'_> {
    if html.starts_with(COMMENT_START) {
        let end = html
            .find(COMMENT_END)
            .map_or(html.len(), |position| position + COMMENT_END.len());
        return Piece::Comment(html.get(..end).unwrap_or(html));
    }
    if html.starts_with('<') {
        return Piece::Tag(html.get(..tag_length(html)).unwrap_or(html));
    }
    let end = html.find('<').unwrap_or(html.len());
    Piece::Text(html.get(..end).unwrap_or(html))
}

/// The length of the tag `html` starts with: up to the first `>` outside quotes.
fn tag_length(html: &str) -> usize {
    let mut is_inside_quotes = false;
    for (position, character) in html.char_indices() {
        match character {
            '"' => is_inside_quotes = !is_inside_quotes,
            '>' if !is_inside_quotes => return position + 1,
            _ => {}
        }
    }
    html.len()
}

/// The value of the attribute `name` in `tag`, as it is written.
#[must_use]
pub fn attribute<'tag>(tag: &'tag str, name: &str) -> Option<&'tag str> {
    let opening = format!(" {name}=\"");
    let start = tag.find(&opening)? + opening.len();
    let rest = tag.get(start..)?;
    rest.get(..rest.find('"')?)
}

/// `text` written so that it can stand between two tags or in an attribute.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// The text that [`escape`] and mdBook write this way.
#[must_use]
pub fn unescape(html: &str) -> String {
    html.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        // The last one, or `&amp;lt;` would become `<`.
        .replace("&amp;", "&")
}
