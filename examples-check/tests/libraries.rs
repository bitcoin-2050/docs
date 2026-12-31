//! What the guide and the README say of the libraries: the features they have, and where to put them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// What introduces the name of a feature in the text or in a command.
const FEATURE_MARKS: [&str; 2] = ["feature `", "--features "];

/// The folder that holds the guide, and beside it the crates.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

const NODE_SECTION: &str = "node";

/// The part of this repository that builds the site: no library.
const SITE_BUILDER: &str = "docs-site-builder";

/// What opens a list of features in a `Cargo.toml`.
const FEATURE_LIST: &str = "features = [";

/// The features that `text` names, in its sentences, its commands and its lines of a `Cargo.toml`.
fn features_named_in(text: &str) -> Vec<&str> {
    let after_marks = FEATURE_MARKS
        .iter()
        .flat_map(|mark| text.split(mark).skip(1));
    let in_a_sentence = after_marks.filter_map(|rest| rest.split(['`', ' ', '\n']).next());
    let lists = text
        .split(FEATURE_LIST)
        .skip(1)
        .filter_map(|rest| rest.split(']').next());
    let in_a_list = lists.flat_map(|list| list.split('"').skip(1).step_by(2));
    in_a_sentence.chain(in_a_list).collect()
}

/// The features that a `Cargo.toml` declares.
fn features_declared_in(manifest: &str) -> Vec<&str> {
    let after_heading = manifest.lines().skip_while(|line| *line != "[features]");
    after_heading
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once(" = ["))
        .map(|(name, _)| name)
        .collect()
}

/// The features named by the pages of `section` that its crate does not have.
fn unknown_features(section: &str) -> io::Result<Vec<String>> {
    let manifest =
        fs::read_to_string(repository().join(format!("../crates/{section}/Cargo.toml")))?;
    let declared = features_declared_in(&manifest);
    let mut unknown = Vec::new();
    for page in fs::read_dir(repository().join("guide").join(section))? {
        let text = fs::read_to_string(page?.path())?;
        for name in features_named_in(&text) {
            if !declared.contains(&name) {
                unknown.push(name.to_owned());
            }
        }
    }
    Ok(unknown)
}

#[test]
fn derived_every_feature_that_the_guide_names_exists() {
    let sections = fs::read_dir(repository().join("guide")).unwrap();
    for section in sections.map(Result::unwrap) {
        let name = section.file_name().into_string().unwrap();
        // Those in C are in `c_libraries.rs`, and the node in `node_section`.
        let is_in_c = repository().join("../c-libraries").join(&name).exists();
        if section.path().is_dir() && !is_in_c && name != NODE_SECTION {
            assert_eq!(
                unknown_features(&name).unwrap(),
                Vec::<String>::new(),
                "{name}"
            );
        }
    }
}

/// The directory of the library that a `Cargo.toml` names `bitcoin2050-<name>`: the two schemes that exist in C too have `-rs`
/// at the end of theirs.
fn directory_of_library(name: &str) -> &str {
    match name {
        "p521-schnorr" => "p521-schnorr-rs",
        "shrincs" => "shrincs-rs",
        other => other,
    }
}

/// The directories of the libraries that the lines of a `Cargo.toml` ask for, from crates.io or from beside, sorted.
fn libraries_used_by(manifest: &str) -> Vec<&str> {
    let named = manifest.lines().filter_map(|line| {
        let (name, _) = line.strip_prefix("bitcoin2050-")?.split_once(" = ")?;
        Some(directory_of_library(name))
    });
    let mut used: Vec<&str> = named.filter(|name| *name != SITE_BUILDER).collect();
    used.sort_unstable();
    used
}

/// The libraries that the README tells to clone: a list of those in Rust, then a list of those in C.
fn libraries_cloned_by(readme: &str) -> [Vec<&str>; 2] {
    let mut lists = readme.split("for name in ").skip(1);
    [(); 2].map(|()| names_of_list(lists.next().unwrap_or_default()))
}

fn names_of_list(after_command: &str) -> Vec<&str> {
    let names = after_command.split("\ndo").next();
    names
        .into_iter()
        .flat_map(str::split_whitespace)
        .filter(|word| *word != "\\")
        .collect()
}

/// The first version of Rust that a `Cargo.toml` accepts.
fn rust_version_of(manifest: &str) -> Option<&str> {
    let after_name = manifest.split("\nrust-version = \"").nth(1)?;
    after_name.split('"').next()
}

#[test]
fn derived_the_guide_asks_for_the_same_rust_as_the_library() {
    let manifest = fs::read_to_string(repository().join("examples-check/Cargo.toml")).unwrap();
    for library in libraries_used_by(&manifest) {
        let crate_manifest = repository().join(format!("../crates/{library}/Cargo.toml"));
        let crate_manifest = fs::read_to_string(crate_manifest).unwrap();
        let version = rust_version_of(&crate_manifest).unwrap();
        let first_page = repository().join(format!("guide/{library}/README.md"));
        let first_page = fs::read_to_string(first_page).unwrap();
        let expected = format!("You need Rust {version} or later");
        assert!(first_page.contains(&expected), "{library}: {expected}");
    }
}

/// The license of each library, as the table of the guide gives it.
fn licenses_in(page: &str) -> BTreeMap<&str, &str> {
    let mut licenses = BTreeMap::new();
    for line in page.lines() {
        let cells = line
            .strip_suffix(" |")
            .and_then(|row| row.rsplit_once(" | "));
        let Some((library, license)) = cells else {
            continue;
        };
        // Between backquotes, with or without a link around.
        if let Some(name) = library.split('`').nth(1) {
            licenses.insert(name, license);
        }
    }
    licenses
}

/// The license of the library in `directory`: that of its `Cargo.toml`, or MIT for those in C, whose
/// `LICENSE` file says so.
fn license_of(directory: &Path) -> io::Result<String> {
    let manifest = directory.join("Cargo.toml");
    if !manifest.exists() {
        let text = fs::read_to_string(directory.join("LICENSE"))?;
        let title = text.lines().next().unwrap_or_default();
        return Ok(title.trim_end_matches(" License").to_owned());
    }
    let manifest = fs::read_to_string(manifest)?;
    let after_name = manifest.split("\nlicense = \"").nth(1).unwrap_or_default();
    Ok(after_name.split('"').next().unwrap_or_default().to_owned())
}

#[test]
fn derived_the_guide_gives_the_license_of_every_library() {
    let page = fs::read_to_string(repository().join("guide/licenses.md")).unwrap();
    let given = licenses_in(&page);
    let readme = fs::read_to_string(repository().join("README.md")).unwrap();
    let [in_rust, in_c] = libraries_cloned_by(&readme);
    assert_eq!(given.len(), in_rust.len() + in_c.len());
    for (parent, names) in [("../crates", in_rust), ("../c-libraries", in_c)] {
        for name in names {
            let license = license_of(&repository().join(parent).join(name)).unwrap();
            assert_eq!(given.get(name), Some(&license.as_str()), "{name}");
        }
    }
}

/// "The libraries under Apache-2.0 and MIT use none of those under the AGPL."
#[test]
fn derived_the_free_libraries_use_none_under_the_agpl() {
    let page = fs::read_to_string(repository().join("guide/licenses.md")).unwrap();
    let licenses = licenses_in(&page);
    for (name, license) in &licenses {
        let manifest = repository().join(format!("../crates/{name}/Cargo.toml"));
        if license.starts_with("AGPL") || !manifest.exists() {
            continue;
        }
        let manifest = fs::read_to_string(manifest).unwrap();
        let after_heading = manifest
            .split("\n[dependencies]")
            .nth(1)
            .unwrap_or_default();
        let dependencies = after_heading.split("\n[").next().unwrap_or_default();
        for used in libraries_used_by(dependencies) {
            assert!(!licenses[used].starts_with("AGPL"), "{name} uses {used}");
        }
    }
}

#[test]
fn derived_the_readme_clones_every_library_that_the_examples_use() {
    let manifest = fs::read_to_string(repository().join("examples-check/Cargo.toml")).unwrap();
    let readme = fs::read_to_string(repository().join("README.md")).unwrap();
    let used = libraries_used_by(&manifest);
    assert_ne!(used, [] as [&str; 0]);
    let [in_rust, in_c] = libraries_cloned_by(&readme);
    assert_eq!(in_rust, used);
    assert_eq!(in_c, ["p521-schnorr", "shrincs"]);
}

#[test]
fn neutral_a_library_is_the_same_from_crates_io_and_from_beside() {
    let from_beside = "bitcoin2050-zstd = { path = \"../zstd\", version = \"1.0.0\" }\nbitcoin2050-shrincs = { path = \"../shrincs-rs\" }\n";
    let from_crates_io =
        "bitcoin2050-zstd = \"1.0.0\"\nbitcoin2050-shrincs = \"1.0.0\"\nserde = \"1\"\n";
    assert_eq!(libraries_used_by(from_beside), ["shrincs-rs", "zstd"]);
    assert_eq!(libraries_used_by(from_crates_io), ["shrincs-rs", "zstd"]);
}

#[test]
fn breaking_a_feature_that_the_crate_no_longer_has_is_seen() {
    let manifest = "[features]\nnew-name = [\"other\"]\n\n[dependencies]\nold-name = [1]\n";
    assert_eq!(features_declared_in(manifest), ["new-name"]);
    let page = "The feature `old-name` helps.\ncargo add x --features new-name\n";
    assert_eq!(features_named_in(page), ["old-name", "new-name"]);
    let line =
        "x = { version = \"1\", default-features = false, features = [\"old-name\", \"std\"] }";
    assert_eq!(features_named_in(line), ["old-name", "std"]);
}
