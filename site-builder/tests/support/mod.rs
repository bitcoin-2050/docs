// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The guide of this repository, as the tests read it.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test code: a failing unwrap or index is the test failure, with its location"
)]
#![allow(dead_code, reason = "each test file uses a part of it")]

use std::fs;
use std::path::{Path, PathBuf};

use bitcoin2050_docs_site_builder::guide::{Page, SUMMARY_FILE, Summary};
use bitcoin2050_docs_site_builder::markdown::{CodeBlock, code_blocks};

pub(crate) fn guide_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../guide")
}

pub(crate) fn summary() -> Summary {
    Summary::parse(&read_page(SUMMARY_FILE)).unwrap()
}

pub(crate) fn pages() -> Vec<Page> {
    summary().read_pages(&guide_directory()).unwrap()
}

pub(crate) fn read_page(source: &str) -> String {
    fs::read_to_string(guide_directory().join(source)).unwrap()
}

/// Every code block of the guide, with the page that holds it.
pub(crate) fn every_code_block() -> Vec<(String, CodeBlock)> {
    let mut blocks = Vec::new();
    for page in pages() {
        for block in code_blocks(&read_page(&page.source)) {
            blocks.push((page.source.clone(), block));
        }
    }
    assert_ne!(blocks.len(), 0);
    blocks
}

/// `rust` for `rust,no_run`.
pub(crate) fn language_name(fence: &str) -> &str {
    fence.split(',').next().unwrap_or(fence)
}

/// Every Markdown file under the guide, from its root.
pub(crate) fn markdown_files() -> Vec<String> {
    let root = guide_directory();
    let mut directories = vec![root.clone()];
    let mut files = Vec::new();
    while let Some(directory) = directories.pop() {
        for listed in fs::read_dir(directory).unwrap() {
            let path = listed.unwrap().path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                let relative = path.strip_prefix(&root).unwrap();
                files.push(relative.to_str().unwrap().to_owned());
            }
        }
    }
    files
}
