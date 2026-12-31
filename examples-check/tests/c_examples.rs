// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Every example in C of the guide, compiled with each warning as an error, then run under the
//! sanitizers of addresses and of undefined behaviour.
//!
//! `tests/c_bad_data` holds a program for each of them. It includes the example as the page shows it,
//! and calls its functions with bytes that are changed, cut or missing.

use std::error::Error;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

/// The flags for the examples: the C of the libraries, and nothing that a compiler warns about.
const EXAMPLE_FLAGS: [&str; 6] = [
    "-std=c99",
    "-Wall",
    "-Wextra",
    "-Wpedantic",
    "-Werror",
    "-pthread",
];
/// A read outside of a buffer stops the program, as does a shift or a sum that C does not define.
const SANITIZER_FLAGS: [&str; 4] = [
    "-g",
    "-O1",
    "-fsanitize=address,undefined",
    "-fno-sanitize-recover=all",
];

/// Far more than any of them takes: a program that is still there does not end.
const LONGEST_RUN: Duration = Duration::from_secs(120);
const PAUSE: Duration = Duration::from_millis(20);
/// Names another compiler than `clang`. It is not `CC`, which would also choose that of the crates.
const COMPILER_VARIABLE: &str = "EXAMPLES_CC";

/// A library in C, and how to compile it.
struct Library {
    /// The start of the name of its examples: that of its section.
    section: &'static str,
    source: &'static str,
    /// What turns its modules on.
    definitions: &'static [&'static str],
}

const LIBRARIES: [Library; 2] = [
    Library {
        section: "shrincs",
        source: "shrincs/src/shrincs.c",
        // The engine of 64-bit ARM processors. It is nothing on the others.
        definitions: &["-DSHRINCS_ARM_SHA2=1"],
    },
    Library {
        section: "p521_schnorr",
        source: "p521-schnorr/src/p521_schnorr.c",
        definitions: &[
            "-DP521_SCHNORR_MODULE_TWEAK",
            "-DP521_SCHNORR_MODULE_DERIVATION",
            "-DP521_SCHNORR_MODULE_MUSIG2",
            "-DP521_SCHNORR_MODULE_ADAPTOR",
            "-DP521_SCHNORR_MODULE_FROST",
        ],
    },
];

type Outcome<Value> = Result<Value, Box<dyn Error>>;

fn library_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../c-libraries")
}

/// Where `build.rs` puts the examples of the pages.
fn examples_directory() -> PathBuf {
    Path::new(env!("OUT_DIR")).join("c")
}

fn bad_data_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c_bad_data")
}

fn compiler() -> String {
    env::var(COMPILER_VARIABLE).unwrap_or_else(|_| "clang".to_owned())
}

/// The names of the files in C of a directory, in order.
fn c_files_of(directory: &Path) -> Outcome<Vec<PathBuf>> {
    let mut files = Vec::new();
    for listed in fs::read_dir(directory)? {
        let path = listed?.path();
        if path.extension() == Some(OsStr::new("c")) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn name_of(program: &Path) -> Outcome<&str> {
    let name = program.file_stem().and_then(OsStr::to_str);
    Ok(name.ok_or("a program without a name")?)
}

/// The library that `program` uses. The section `p521_schnorr_rs` has no program in C.
fn library_of(program: &Path) -> Outcome<&'static Library> {
    let name = name_of(program)?;
    let library = LIBRARIES
        .iter()
        .find(|library| name.starts_with(library.section));
    Ok(library.ok_or_else(|| format!("no library for {name}"))?)
}

/// Waits for the end of a program, or puts an end to it.
fn outcome_of(mut child: Child) -> Outcome<Option<String>> {
    let started = Instant::now();
    while child.try_wait()?.is_none() {
        if started.elapsed() > LONGEST_RUN {
            child.kill()?;
            child.wait()?;
            return Ok(Some("it does not end".to_owned()));
        }
        thread::sleep(PAUSE);
    }
    Ok(failure_of(&child.wait_with_output()?))
}

/// What a command said, if it failed.
fn failure_of(output: &Output) -> Option<String> {
    if output.status.success() {
        return None;
    }
    let said = String::from_utf8_lossy(&output.stderr);
    Some(format!("{}: {said}", output.status))
}

/// Compiles `program` with its library, in a directory of this test, and runs it.
fn run(program: &Path, test_name: &str) -> Outcome<Option<String>> {
    let library = library_of(program)?;
    let source = library_directory().join(library.source);
    let headers = source
        .parent()
        .and_then(Path::parent)
        .ok_or("a library without its directory")?
        .join("include");
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test_name);
    fs::create_dir_all(&directory)?;
    let executable = directory.join(name_of(program)?);

    let compiled = Command::new(compiler())
        .args(EXAMPLE_FLAGS)
        .args(SANITIZER_FLAGS)
        .args(library.definitions)
        .arg("-I")
        .arg(&headers)
        .arg("-I")
        .arg(examples_directory())
        .args([program, &source])
        .arg("-o")
        .arg(&executable)
        .output()?;
    if let Some(failure) = failure_of(&compiled) {
        return Ok(Some(format!("it does not compile: {failure}")));
    }
    let child = Command::new(&executable)
        .current_dir(&directory)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    outcome_of(child)
}

fn failures_of(programs: &[PathBuf], test_name: &str) -> Outcome<Vec<String>> {
    let mut failures = Vec::new();
    for program in programs {
        if let Some(failure) = run(program, test_name)? {
            failures.push(format!("{}: {failure}", name_of(program)?));
        }
    }
    Ok(failures)
}

#[test]
fn passing_every_example_in_c_compiles_and_runs() {
    let examples = c_files_of(&examples_directory()).unwrap();
    assert_ne!(examples, [] as [PathBuf; 0]);
    let failures = failures_of(&examples, "examples").unwrap();
    assert_eq!(failures, [] as [String; 0], "{}", failures.join("\n"));
}

#[test]
fn breaking_every_example_in_c_refuses_bad_data() {
    let programs = c_files_of(&bad_data_directory()).unwrap();
    let failures = failures_of(&programs, "bad-data").unwrap();
    assert_eq!(failures, [] as [String; 0], "{}", failures.join("\n"));
}

/// An example without its program of bad data is not tested as the others are.
#[test]
fn derived_every_example_in_c_has_its_bad_data() {
    let names = |directory: &Path| -> Vec<String> {
        let files = c_files_of(directory).unwrap();
        let names = files.iter().map(|file| name_of(file).unwrap().to_owned());
        names.collect()
    };
    assert_eq!(names(&examples_directory()), names(&bad_data_directory()));
}

/// The sanitizers must see a read outside of a buffer, or the two first tests prove little.
#[test]
fn breaking_a_program_that_reads_too_far_is_caught() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reads-too-far");
    fs::create_dir_all(&directory).unwrap();
    let program = directory.join("p521_schnorr_reads_too_far.c");
    let source = "#include <p521_schnorr.h>\n#include <string.h>\n\
        int main(int count, char **arguments) {\n\
        unsigned char bytes[66];\n(void)arguments;\nmemset(bytes, 1, sizeof(bytes));\n\
        return bytes[65 + count] == 2;\n}\n";
    fs::write(&program, source).unwrap();
    let failure = run(&program, "reads-too-far").unwrap().unwrap();
    assert!(failure.contains("out of bounds"), "{failure}");
}
