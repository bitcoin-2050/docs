// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The code blocks of a page, for the checks made before anything is built.

/// What opens and closes a code block.
const FENCE: &str = "```";

/// A block of code of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeBlock {
    /// The line it opens at, from 1.
    pub line_number: usize,
    /// What follows the opening fence: `rust`, `rust,no_run`, `sh`.
    pub language: String,
    /// Its lines, each with its end.
    pub code: String,
}

/// The code blocks of `markdown`, in order.
#[must_use]
pub fn code_blocks(markdown: &str) -> Vec<CodeBlock> {
    let mut blocks = Vec::new();
    let mut open_block: Option<CodeBlock> = None;
    for (position, line) in markdown.lines().enumerate() {
        match (open_block.take(), line.strip_prefix(FENCE)) {
            (Some(block), Some(_)) => blocks.push(block),
            (Some(mut block), None) => {
                block.code.push_str(line);
                block.code.push('\n');
                open_block = Some(block);
            }
            (None, Some(language)) => {
                open_block = Some(CodeBlock {
                    line_number: position + 1,
                    language: language.to_owned(),
                    code: String::new(),
                });
            }
            (None, None) => {}
        }
    }
    blocks.extend(open_block);
    blocks
}
