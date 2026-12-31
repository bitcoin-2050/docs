// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The examples of the guide, given what a stranger or a bad disk would give them: bytes that are
//! changed, cut or missing, lists with a hole, false amounts.
//!
//! Each module holds an example as the page shows it, then its tests. What is tested is what a
//! reader copies: `build.rs` takes it out of the page.

#![allow(
    dead_code,
    reason = "each example has a `main`, which the doctests run"
)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code: a failing unwrap or index is the test failure, with its location"
)]
#![allow(
    clippy::pedantic,
    clippy::type_complexity,
    clippy::cloned_ref_to_slice_refs,
    clippy::wildcard_enum_match_arm,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::shadow_unrelated,
    unused_qualifications,
    reason = "the examples are written for a reader, in the fewest lines that are clear"
)]

mod block_files;
mod codecs;
mod coins;
mod consensus;
mod damage;
mod ipc;
mod mempool;
mod network;
mod p521;
mod primitives;
mod private_line;
mod script;
mod shrincs;
mod template;
mod validation;
mod zmtp;
mod zstd;
