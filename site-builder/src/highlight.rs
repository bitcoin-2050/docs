// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The colours of the code, put in the page when it is built: the reader's browser runs nothing
//! for them, and needs no script.
//!
//! This is not a parser. It tells comments, strings, numbers, keywords and names of types apart,
//! which is what a reader looks for, and never changes the text.

use crate::html::escape;

/// A language of the examples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Language {
    Rust,
    Clang,
    Shell,
    Settings,
}

impl Language {
    fn of_name(name: &str) -> Option<Language> {
        match name {
            "rust" => Some(Language::Rust),
            "c" => Some(Language::Clang),
            "sh" => Some(Language::Shell),
            "toml" | "cmake" => Some(Language::Settings),
            _ => None,
        }
    }

    fn line_comment(self) -> &'static str {
        match self {
            Language::Rust | Language::Clang => "//",
            Language::Shell | Language::Settings => "#",
        }
    }

    fn keywords(self) -> &'static [&'static str] {
        match self {
            Language::Rust => &RUST_KEYWORDS,
            Language::Clang => &C_KEYWORDS,
            Language::Shell | Language::Settings => &[],
        }
    }

    /// In Rust and in C, a name that starts with a capital is a type or a constant.
    fn has_capitalized_types(self) -> bool {
        matches!(self, Language::Rust | Language::Clang)
    }
}

const RUST_KEYWORDS: [&str; 36] = [
    "as", "async", "await", "bool", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "type", "use", "where",
    "while",
];

const C_KEYWORDS: [&str; 26] = [
    "break", "case", "char", "const", "continue", "define", "do", "else", "enum", "extern", "for",
    "if", "include", "int", "long", "return", "size_t", "sizeof", "static", "struct", "switch",
    "typedef", "uint32_t", "unsigned", "void", "while",
];

/// What a piece of code is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Plain,
    Comment,
    Text,
    Number,
    Keyword,
    TypeName,
    Program,
    Flag,
}

impl TokenKind {
    /// The class of its colour, in the style sheet of the theme.
    fn class(self) -> Option<&'static str> {
        match self {
            TokenKind::Plain => None,
            TokenKind::Comment => Some("token-comment"),
            TokenKind::Text => Some("token-string"),
            TokenKind::Number => Some("token-number"),
            TokenKind::Keyword => Some("token-keyword"),
            TokenKind::TypeName => Some("token-type"),
            TokenKind::Program => Some("token-program"),
            TokenKind::Flag => Some("token-flag"),
        }
    }
}

/// `code` in HTML, its parts in colour when `language_name` is a language known here.
#[must_use]
pub fn highlight(language_name: &str, code: &str) -> String {
    let Some(language) = Language::of_name(language_name) else {
        return escape(code);
    };
    let mut html = String::with_capacity(code.len() * 2);
    let mut position = 0;
    while let Some(rest) = code.get(position..).filter(|rest| !rest.is_empty()) {
        let before = code.get(..position).unwrap_or_default();
        let (kind, length) = next_token(language, before, rest);
        let text = rest.get(..length).unwrap_or(rest);
        match kind.class() {
            Some(class) => {
                html.push_str("<span class=\"");
                html.push_str(class);
                html.push_str("\">");
                html.push_str(&escape(text));
                html.push_str("</span>");
            }
            None => html.push_str(&escape(text)),
        }
        position += text.len();
    }
    html
}

/// The kind and the length of the first token of `rest`, which follows `before`.
fn next_token(language: Language, before: &str, rest: &str) -> (TokenKind, usize) {
    if let Some(length) = comment_length(language, before, rest) {
        return (TokenKind::Comment, length);
    }
    if let Some(length) = string_length(language, rest) {
        return (TokenKind::Text, length);
    }
    let first = rest.chars().next().unwrap_or_default();
    if language == Language::Shell && !first.is_whitespace() {
        return shell_word(before, rest);
    }
    if first.is_ascii_digit() {
        return (TokenKind::Number, number_length(rest));
    }
    if is_word_character(first) {
        let length = length_while(rest, is_word_character);
        let word = rest.get(..length).unwrap_or(rest);
        return (word_kind(language, word), length);
    }
    (TokenKind::Plain, first.len_utf8())
}

fn word_kind(language: Language, word: &str) -> TokenKind {
    if language.keywords().contains(&word) {
        return TokenKind::Keyword;
    }
    let starts_with_capital = word.starts_with(|first: char| first.is_ascii_uppercase());
    if language.has_capitalized_types() && starts_with_capital {
        return TokenKind::TypeName;
    }
    TokenKind::Plain
}

/// A word of a command: the program first, then its flags and the rest.
fn shell_word(before: &str, rest: &str) -> (TokenKind, usize) {
    let length = length_while(rest, |character| !character.is_whitespace());
    let line_so_far = before.rsplit('\n').next().unwrap_or_default();
    let is_continued = before.ends_with("\\\n") || before.trim_end_matches(' ').ends_with("\\\n");
    let follows_another = line_so_far.trim_end().ends_with("&&");
    if (line_so_far.trim().is_empty() && !is_continued) || follows_another {
        return (TokenKind::Program, length);
    }
    if rest.starts_with('-') {
        return (TokenKind::Flag, length);
    }
    (TokenKind::Plain, length)
}

fn comment_length(language: Language, before: &str, rest: &str) -> Option<usize> {
    if language == Language::Rust || language == Language::Clang {
        if rest.starts_with("/*") {
            return Some(rest.find("*/").map_or(rest.len(), |end| end + 2));
        }
    } else if !(before.is_empty() || before.ends_with(char::is_whitespace)) {
        // In a shell, `#` opens a comment at the start of a word only.
        return None;
    }
    rest.starts_with(language.line_comment())
        .then(|| length_while(rest, |character| character != '\n'))
}

fn string_length(language: Language, rest: &str) -> Option<usize> {
    if language == Language::Rust {
        if let Some(length) = raw_string_length(rest) {
            return Some(length);
        }
        if rest.starts_with('\'') {
            return character_length(rest);
        }
    }
    let quote = rest
        .chars()
        .next()
        .filter(|first| matches!(first, '"' | '\''))?;
    Some(quoted_length(rest, quote))
}

/// `r"..."` or `r#"..."#`.
fn raw_string_length(rest: &str) -> Option<usize> {
    let after_letter = rest.strip_prefix('r')?;
    let hash_count = length_while(after_letter, |character| character == '#');
    let hashes = after_letter.get(..hash_count)?;
    let opening = format!("r{hashes}\"");
    let content = rest.strip_prefix(opening.as_str())?;
    let closing = format!("\"{hashes}");
    let content_length = content.find(&closing)?;
    Some(opening.len() + content_length + closing.len())
}

/// `'x'` or `'\n'`; `None` for a lifetime.
fn character_length(rest: &str) -> Option<usize> {
    let mut characters = rest.char_indices().skip(1);
    let (_, first) = characters.next()?;
    if first == '\\' {
        characters.next()?;
    }
    let (end, last) = characters.next()?;
    (last == '\'').then_some(end + 1)
}

/// From an opening `quote` to the closing one, a quote after a backslash left out.
fn quoted_length(rest: &str, quote: char) -> usize {
    let mut is_escaped = false;
    for (position, character) in rest.char_indices().skip(1) {
        if is_escaped {
            is_escaped = false;
        } else if character == '\\' {
            is_escaped = true;
        } else if character == quote {
            return position + 1;
        }
    }
    rest.len()
}

/// Digits, `_`, letters of a base or a suffix, and a dot when a digit follows: `0..32` is two
/// numbers.
fn number_length(rest: &str) -> usize {
    let whole = length_while(rest, is_word_character);
    let after = rest.get(whole..).unwrap_or_default();
    let mut following = after.chars();
    let is_decimal = following.next() == Some('.')
        && following.next().is_some_and(|digit| digit.is_ascii_digit());
    if !is_decimal {
        return whole;
    }
    let decimals = after.get(1..).unwrap_or_default();
    whole + 1 + length_while(decimals, is_word_character)
}

fn is_word_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

fn length_while(text: &str, is_kept: impl Fn(char) -> bool) -> usize {
    text.find(|character| !is_kept(character))
        .unwrap_or(text.len())
}
