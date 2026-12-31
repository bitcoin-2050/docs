// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! What can happen to bytes on their way.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// A file of the examples.
pub(crate) fn file(name: &str) -> Vec<u8> {
    fs::read(name).unwrap()
}

/// `bytes` cut after each of its first bytes, none included, `step` apart.
pub(crate) fn cuts(bytes: &[u8], step: usize) -> impl Iterator<Item = &[u8]> {
    (0..bytes.len()).step_by(step).map(|end| &bytes[..end])
}

/// `bytes` with one bit changed, at every place, `step` apart.
pub(crate) fn changes(bytes: &[u8], step: usize) -> impl Iterator<Item = Vec<u8>> + '_ {
    (0..bytes.len()).step_by(step).map(|position| {
        let mut changed = bytes.to_vec();
        changed[position] ^= 1;
        changed
    })
}

/// `bytes` with the last bit changed.
pub(crate) fn last_changed(bytes: &[u8]) -> Vec<u8> {
    let mut changed = bytes.to_vec();
    *changed.last_mut().unwrap() ^= 1;
    changed
}

/// A directory of its own for one test, removed at its end.
pub(crate) struct TestDirectory(PathBuf);

impl TestDirectory {
    /// An empty one. `name` is that of the test.
    pub(crate) fn new(name: &str) -> TestDirectory {
        let path = std::env::temp_dir().join(format!("bad-data-{}-{name}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        TestDirectory(path)
    }

    /// A copy of the `blocks` directory of the examples.
    pub(crate) fn with_blocks(name: &str) -> TestDirectory {
        let directory = TestDirectory::new(name);
        for listed in fs::read_dir("blocks").unwrap() {
            let from = listed.unwrap().path();
            fs::copy(&from, directory.path().join(from.file_name().unwrap())).unwrap();
        }
        directory
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

/// How long ago a node wrote the files that these tests damage. A file written a moment ago may be one that a
/// running node is writing, and is waited for.
const SINCE_THE_NODE_STOPPED: Duration = Duration::from_secs(3_600);

/// Writes `bytes` in the file at `path`, dated as those of a node that stopped.
pub(crate) fn write_as_a_stopped_node(path: &Path, bytes: &[u8]) {
    let mut file = fs::File::create(path).unwrap();
    file.write_all(bytes).unwrap();
    file.set_modified(SystemTime::now() - SINCE_THE_NODE_STOPPED)
        .unwrap();
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        // The test has its verdict: what could not be removed is left to the system.
        drop(fs::remove_dir_all(&self.0));
    }
}
