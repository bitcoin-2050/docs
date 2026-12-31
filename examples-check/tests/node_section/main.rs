// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The section about the node, against a real one. `./check.sh` builds it from `../node`; to take
//! programs built elsewhere, name their directory in `NODE_PROGRAMS`.
//!
//! The commands of a page are played in order, in one shell, on regtest and 127.0.0.1. What the page
//! shows after them is compared with what they print.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test code: a failing unwrap or index is the test failure, with its location"
)]

mod player;
mod programs;
mod shown;
mod words;
