// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The programs a page calls: those of the node, and the small miner that the section makes.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The program of the page about it.
const MINER: &str = "regtest-miner";
const BUILT_MINER: &str = env!("CARGO_BIN_EXE_regtest-miner");
/// Those that a page calls as they are.
const UNTOUCHED: [&str; 3] = ["bitcoin2050-wallet", "bitcoin2050-tx", "bitcoin2050-util"];
/// Those that a script of `in-the-way` calls.
const BEHIND_A_SCRIPT: [&str; 2] = ["bitcoin2050d", "bitcoin2050-cli"];

/// The directory of the node's programs.
pub(crate) fn of_the_node() -> PathBuf {
    let directory = std::env::var_os("NODE_PROGRAMS").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../node/target/debug"),
        PathBuf::from,
    );
    for name in BEHIND_A_SCRIPT.iter().chain(&UNTOUCHED) {
        let program = directory.join(name);
        assert!(
            program.exists(),
            "{} is not built: run ./check.sh, or `cargo build` in ../node",
            program.display()
        );
    }
    directory.canonicalize().unwrap()
}

/// Fills `directory` with what stands first in the PATH of a page.
pub(crate) fn put_in_the_way(directory: &Path) {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/node_section/in-the-way");
    let node = of_the_node();
    for name in BEHIND_A_SCRIPT {
        link(&scripts.join(name), &directory.join(name));
    }
    for name in UNTOUCHED {
        link(&node.join(name), &directory.join(name));
    }
    link(Path::new(BUILT_MINER), &directory.join(MINER));
}

fn link(program: &Path, name: &Path) {
    std::os::unix::fs::symlink(program, name).unwrap();
}

/// What a program of the node prints when asked for its help.
pub(crate) fn help_of(name: &str) -> String {
    let answer = Command::new(of_the_node().join(name))
        .arg("-help")
        .output()
        .unwrap();
    assert!(answer.status.success(), "{name}");
    String::from_utf8(answer.stdout).unwrap()
}
