// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The commit of the site, made by `commit-site.sh` in a repository of the test.

#![allow(
    clippy::unwrap_used,
    reason = "test code: a failing unwrap is the test failure, with its location"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const AUTHOR: &str = "The Author <author@example.org>";

/// A repository with one commit, a site to publish, and no trace of the settings of this machine.
struct Repository {
    directory: PathBuf,
}

impl Repository {
    /// `name` is that of the test.
    fn new(name: &str) -> Repository {
        let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if directory.exists() {
            fs::remove_dir_all(&directory).unwrap();
        }
        fs::create_dir_all(directory.join("site")).unwrap();
        let repository = Repository { directory };
        repository.git(&["init", "--quiet", "--initial-branch=main"]);
        repository.git(&["config", "user.name", "The Author"]);
        repository.git(&["config", "user.email", "author@example.org"]);
        repository.write(".gitignore", "site/\n");
        repository.write("site/index.html", "the first page");
        repository.git(&["add", ".gitignore"]);
        repository.git(&["commit", "--quiet", "--message", "Start"]);
        repository
    }

    fn write(&self, path: &str, content: &str) {
        fs::write(self.directory.join(path), content).unwrap();
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(&self.directory)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null");
        command
    }

    fn git(&self, arguments: &[&str]) -> String {
        let output = self.command("git").args(arguments).output().unwrap();
        assert!(output.status.success(), "git {arguments:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    /// Runs the script where the environment names somebody else. Whether it succeeded.
    fn commit_site(&self) -> bool {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../commit-site.sh");
        let output = self
            .command(script.to_str().unwrap())
            .arg("site")
            .env("GIT_AUTHOR_NAME", "Somebody Else")
            .env("GIT_AUTHOR_EMAIL", "else@example.org")
            .env("GIT_COMMITTER_NAME", "Somebody Else")
            .env("GIT_COMMITTER_EMAIL", "else@example.org")
            .output()
            .unwrap();
        output.status.success()
    }
}

#[test]
fn passing_the_commit_of_the_site_has_the_author_of_the_repository_and_no_other() {
    let repository = Repository::new("one-author");
    assert!(repository.commit_site());
    let shown = repository.git(&["log", "--format=%an <%ae>|%cn <%ce>|%B", "gh-pages"]);
    let start = repository.git(&["rev-parse", "--short", "main"]);
    let message = format!("Publish the guide of {start}");
    assert_eq!(shown, format!("{AUTHOR}|{AUTHOR}|{message}"));
    let page = repository.git(&["show", "gh-pages:index.html"]);
    assert_eq!(page, "the first page");
}

#[test]
fn breaking_a_repository_that_names_no_author_publishes_nothing() {
    let repository = Repository::new("no-author");
    repository.git(&["config", "--unset", "user.email"]);
    assert!(!repository.commit_site());
    assert_eq!(repository.git(&["branch", "--list", "gh-pages"]), "");
}

#[test]
fn neutral_the_branch_you_work_on_is_not_touched() {
    let repository = Repository::new("same-branch");
    let before = repository.git(&["rev-parse", "HEAD"]);
    assert!(repository.commit_site());
    assert_eq!(repository.git(&["rev-parse", "HEAD"]), before);
    assert_eq!(repository.git(&["status", "--porcelain"]), "");
}

#[test]
fn inverse_a_site_that_did_not_change_makes_no_commit() {
    let repository = Repository::new("no-change");
    assert!(repository.commit_site());
    let first = repository.git(&["rev-parse", "gh-pages"]);
    assert!(repository.commit_site());
    assert_eq!(repository.git(&["rev-parse", "gh-pages"]), first);
}

#[test]
fn derived_a_new_site_follows_the_old_one_and_a_page_taken_away_is_gone() {
    let repository = Repository::new("second-site");
    assert!(repository.commit_site());
    let first = repository.git(&["rev-parse", "gh-pages"]);
    fs::remove_file(repository.directory.join("site/index.html")).unwrap();
    repository.write("site/second.html", "the second page");
    assert!(repository.commit_site());
    assert_eq!(repository.git(&["rev-parse", "gh-pages^"]), first);
    let pages = repository.git(&["ls-tree", "--name-only", "gh-pages"]);
    assert_eq!(pages, "second.html");
}
