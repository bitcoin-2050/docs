// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The colours of the code.

mod support;

use bitcoin2050_docs_site_builder::highlight::highlight;
use bitcoin2050_docs_site_builder::html::{Piece, pieces, unescape};
use support::{every_code_block, language_name};

fn text_of(html: &str) -> String {
    let texts = pieces(html).into_iter().filter_map(|piece| match piece {
        Piece::Text(text) => Some(text),
        Piece::Tag(_) | Piece::Comment(_) => None,
    });
    unescape(&texts.collect::<String>())
}

#[test]
fn passing_each_kind_of_token_has_its_colour() {
    let html = highlight("rust", "let count: Vec<u8> = 'a'; // two");
    assert_eq!(
        html,
        "<span class=\"token-keyword\">let</span> count: \
         <span class=\"token-type\">Vec</span>&lt;u8&gt; = \
         <span class=\"token-string\">'a'</span>; \
         <span class=\"token-comment\">// two</span>"
    );
    assert_eq!(
        highlight("sh", "cargo add --features x"),
        "<span class=\"token-program\">cargo</span> add \
         <span class=\"token-flag\">--features</span> x"
    );
}

/// What looks like the start of a string, a comment or a number, and is not.
#[test]
fn breaking_a_look_alike_is_not_taken_for_a_token() {
    assert_eq!(highlight("rust", "&'a str"), "&amp;'a str");
    assert_eq!(
        highlight("rust", "\"// not a comment\""),
        "<span class=\"token-string\">&quot;// not a comment&quot;</span>"
    );
    assert_eq!(
        highlight("rust", "0..32"),
        "<span class=\"token-number\">0</span>..<span class=\"token-number\">32</span>"
    );
    assert_eq!(
        highlight("sh", "echo a#b"),
        "<span class=\"token-program\">echo</span> a#b"
    );
}

#[test]
fn neutral_a_language_unknown_here_is_only_escaped() {
    assert_eq!(highlight("text", "let a < b"), "let a &lt; b");
}

/// Nothing is lost and nothing is added: a reader copies what the page was written with.
#[test]
fn inverse_the_text_of_every_example_is_unchanged() {
    for (source, block) in every_code_block() {
        let html = highlight(language_name(&block.language), &block.code);
        assert_eq!(
            text_of(&html),
            block.code,
            "{source}, line {}",
            block.line_number
        );
    }
}

#[test]
fn derived_a_text_that_is_cut_still_ends() {
    for cut in ["\"open", "/* open", "r#\"open", "'", "'\\", "é", "\\"] {
        assert_eq!(text_of(&highlight("rust", cut)), cut);
        assert_eq!(text_of(&highlight("c", cut)), cut);
    }
}
