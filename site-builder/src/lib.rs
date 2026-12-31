// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Turns the pages mdBook writes into the site of the guide.
//!
//! mdBook does the most: Markdown, the order of the pages, the search index. What it leaves out is
//! done here, in one pass over its output: an address that never changes for each page, a title and
//! a description of its own, the menu, the colours of the code, and the files the host reads
//! ([`site::write_site`]).
//!
//! A link that leads nowhere stops the build, and says which page holds it. So does a page that a
//! search engine could not read well ([`page_check`]).

pub mod address;
pub mod error;
pub mod guide;
pub mod head;
pub mod highlight;
pub mod host_files;
pub mod html;
pub mod links;
pub mod markdown;
pub mod navigation;
pub mod page_check;
pub mod search_index;
pub mod site;
pub mod structured_data;
pub mod trail;
