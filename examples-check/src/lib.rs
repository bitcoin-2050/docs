// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Every Rust example of the guide, compiled and run as a doctest: `cargo test --doc`.
//!
//! One module for each page, which `build.rs` finds. The examples run in this directory: a file that
//! one of them reads is kept here.

#[cfg(doctest)]
mod pages {
    include!(concat!(env!("OUT_DIR"), "/pages.rs"));
}
