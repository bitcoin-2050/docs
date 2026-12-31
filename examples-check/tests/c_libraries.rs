// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! What the guide says of the libraries in C and of the proofs: the names exist, every status is
//! explained, and the functions said to be proved are those that are.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A library in C: its directory, which is also that of its section, and how its names start.
struct Library {
    directory: &'static str,
    name_starts: &'static [&'static str],
    /// The start of every status, which the page of the errors leaves out.
    status_start: &'static str,
}

const LIBRARIES: [Library; 2] = [
    Library {
        directory: "shrincs",
        name_starts: &[
            "shrincs_",
            "SHRINCS_",
            "bitcoin2050_shrincs",
            "BITCOIN2050_SHRINCS",
        ],
        status_start: "SHRINCS_",
    },
    Library {
        directory: "p521-schnorr",
        name_starts: &["p521_", "P521_", "bitcoin2050_p521", "BITCOIN2050_P521"],
        status_start: "P521_SCHNORR_",
    },
];

/// The repository of the guide. The others are beside it.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| format!("{}: {error}", path.display()))
}

/// Every file under `directory`.
fn files_under(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for listed in fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = listed.path();
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

/// The names in `text` that a program in C could have.
fn names_in(text: &str) -> BTreeSet<&str> {
    text.split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .collect()
}

/// Everything that the library names: in its headers, its sources, its build files, and its file names.
fn names_of(library: &Library) -> BTreeSet<String> {
    let root = repository().join("../c-libraries").join(library.directory);
    let mut files = vec![
        root.join("CMakeLists.txt"),
        root.join("cmake/install.cmake"),
    ];
    files.extend(files_under(&root.join("include")));
    files.extend(files_under(&root.join("src")));
    let mut names = BTreeSet::new();
    for file in files {
        names.extend(names_in(&read(&file)).into_iter().map(str::to_owned));
        let stem = file.file_stem().unwrap_or_default();
        names.insert(stem.to_string_lossy().into_owned());
    }
    names
}

fn page_of(library: &Library, page: &str) -> String {
    read(
        &repository()
            .join("guide")
            .join(library.directory)
            .join(page),
    )
}

/// What `git` says in a repository beside this one. The tests read the last commit: what is being
/// written there is not for the readers yet.
fn git(beside: &str, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(repository().join("..").join(beside))
        .args(arguments)
        .output();
    match output {
        Ok(output) => String::from_utf8_lossy(&output.stdout).into_owned(),
        Err(error) => format!("git {arguments:?}: {error}"),
    }
}

/// The statuses of the public header: the values of the `enum` whose name ends with `_status`.
fn statuses_of(library: &Library) -> BTreeSet<String> {
    let beside = format!("c-libraries/{}", library.directory);
    let mut statuses = BTreeSet::new();
    for header in git(&beside, &["ls-tree", "--name-only", "HEAD", "include/"]).lines() {
        let text = git(&beside, &["show", &format!("HEAD:{header}")]);
        let after_name = text.split("_status {").nth(1).unwrap_or_default();
        let values = after_name.split('}').next().unwrap_or_default();
        for line in values.lines() {
            let name = line.trim().split(" = ").next().unwrap_or_default();
            if let Some(status) = name.strip_prefix(library.status_start) {
                statuses.insert(status.to_owned());
            }
        }
    }
    statuses
}

/// The functions with a proof, for the code in `language`: `rust` or `c`.
fn proved_functions(library: &Library, language: &str) -> BTreeSet<String> {
    let beside = format!("proofs/{}-proofs", library.directory);
    let text = git(&beside, &["show", "HEAD:theorems.json"]);
    let after_language = text.split(&format!("\"{language}\": {{")).nth(1);
    let part = after_language.unwrap_or_default();
    // The other language comes after, or nothing does.
    let part = part.split("\"c\": {").next().unwrap_or_default();
    let after_names = part.split("\"function\": \"").skip(1);
    after_names
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_owned)
        .collect()
}

/// What stands between backquotes in the tables of a page.
fn quoted_in_tables(page: &str) -> BTreeSet<String> {
    let rows = page.lines().filter(|line| line.starts_with('|'));
    rows.flat_map(|row| row.split('`').skip(1).step_by(2))
        .map(str::to_owned)
        .collect()
}

#[test]
fn derived_every_name_of_a_library_in_c_exists() {
    for library in &LIBRARIES {
        let known = names_of(library);
        for page in files_under(&repository().join("guide").join(library.directory)) {
            let text = read(&page);
            for name in names_in(&text) {
                let is_ours = library
                    .name_starts
                    .iter()
                    .any(|start| name.starts_with(start));
                let is_a_start = name.ends_with('_');
                assert!(
                    !is_ours || is_a_start || known.contains(name),
                    "{}: {name}",
                    page.display()
                );
            }
        }
    }
}

#[test]
fn passing_every_status_is_explained_and_no_other() {
    for library in &LIBRARIES {
        let mut statuses = statuses_of(library);
        assert!(statuses.remove("OK"), "{}", library.directory);
        let explained = quoted_in_tables(&page_of(library, "errors.md"));
        let explained: BTreeSet<String> = explained
            .into_iter()
            .filter(|name| name.chars().all(|letter| !letter.is_ascii_lowercase()))
            // A name in full is that of something else.
            .filter(|name| !name.starts_with(library.status_start))
            .collect();
        assert_eq!(explained, statuses, "{}", library.directory);
    }
}

#[test]
fn derived_the_functions_said_to_be_proved_are_those_with_a_theorem() {
    for library in &LIBRARIES {
        let directory = library.directory;
        for (language, section) in [
            ("c", directory.to_owned()),
            ("rust", format!("{directory}-rs")),
        ] {
            let proved = proved_functions(library, language);
            assert_ne!(proved, BTreeSet::new(), "{section}");
            let page = format!("guide/{section}/proofs.md");
            let said = quoted_in_tables(&read(&repository().join(page)));
            assert_eq!(said, proved, "{section}");
        }
    }
}

/// The number of KiB written between `before` and `after` in a text.
fn kib_between(text: &str, before: &str, after: &str) -> Option<u32> {
    let (_, from_the_number) = text.split_once(before)?;
    let (number, _) = from_the_number.split_once(after)?;
    number.parse().ok()
}

/// The two sizes that the header of SHRINCS gives to `name`, in KiB: on Windows it is the second one.
fn stacks_of_the_header(header: &str, name: &str) -> Option<[u32; 2]> {
    let definition = format!("#define {name} ");
    let sizes = header
        .lines()
        .filter_map(|line| line.strip_prefix(&definition));
    let in_bytes: Vec<u32> = sizes.filter_map(|bytes| bytes.parse().ok()).collect();
    let both: [u32; 2] = in_bytes.try_into().ok()?;
    Some(both.map(|bytes| bytes / 1024))
}

/// The stack that a thread needs to sign with SHRINCS in C, and what is overwritten of it.
#[test]
fn derived_the_stacks_of_the_pages_in_c_are_those_of_the_code() {
    let library = repository().join("../c-libraries/shrincs");
    let header = read(&library.join("include/shrincs.h"));
    let build = page_of(&LIBRARIES[0], "build.md");
    let [signs, signs_on_windows] = stacks_of_the_header(&header, "SHRINCS_STACK_BYTES").unwrap();
    let [jobs, jobs_on_windows] =
        stacks_of_the_header(&header, "SHRINCS_STACK_WITH_JOBS_BYTES").unwrap();
    for sentence in [
        format!("`SHRINCS_STACK_BYTES`: {signs} KiB, and {signs_on_windows} KiB on Windows"),
        format!(
            "`SHRINCS_STACK_WITH_JOBS_BYTES`, {jobs} KiB, and {jobs_on_windows} KiB on Windows"
        ),
    ] {
        assert!(build.contains(&sentence), "build.md: {sentence}");
    }

    let wipe = read(&library.join("src/wipe.h"));
    let overwritten = kib_between(&wipe, "SHRINCS_STACK_SCRUB_BYTES (", "u * 1024u)").unwrap();
    assert!(build.contains(&format!("overwrites {overwritten} KiB of it")));
    let safety = page_of(&LIBRARIES[0], "safety.md");
    assert!(safety.contains(&format!("the stack that it used, {overwritten} KiB")));
}

/// The same in Rust, where the README of the crate says what to give.
#[test]
fn derived_the_stack_of_the_page_in_rust_is_that_of_the_crate() {
    let rust = repository().join("../crates/shrincs-rs");
    let secret = read(&rust.join("src/secret.rs"));
    let overwritten = kib_between(&secret, "STACK_SCRUB_BYTES: usize = ", " * 1024;").unwrap();
    let asked = kib_between(
        &read(&rust.join("README.md")),
        "a thread that signs needs ",
        " KiB",
    )
    .unwrap();
    let safety = read(&repository().join("guide/shrincs-rs/safety.md"));
    assert!(safety.contains(&format!("the {overwritten} KiB of stack")));
    assert!(safety.contains(&format!("**Give {asked} KiB of stack")));
}

#[test]
fn breaking_a_name_that_is_nowhere_is_seen() {
    let known = names_of(&LIBRARIES[0]);
    assert!(known.contains("shrincs_verify"));
    assert!(!known.contains("shrincs_verify_everything"));
    assert!(names_in("call `p521_schnorr_verify_all()`.").contains("p521_schnorr_verify_all"));
}
