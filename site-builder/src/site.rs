// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The whole site, from what mdBook wrote.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::address::{generated_file_of, site_file_of};
use crate::error::BuildError;
use crate::guide::{Page, SUMMARY_FILE, SearchText, Summary};
use crate::head::{NOT_FOUND_SOURCE, head_of};
use crate::highlight::highlight;
use crate::host_files::{DOMAIN_FILE, host_files};
use crate::html::{Piece, attribute, pieces, unescape};
use crate::links::{LinkTarget, with_site_links};
use crate::navigation::{menu_of, neighbours_of};
use crate::page_check::{check_page, check_search_texts};
use crate::search_index::with_site_addresses;
use crate::trail::{trail_of, visible_trail};

/// What the theme leaves in each page for this program to fill.
const HEAD_MARK: &str = "<!-- page: head -->";
const MENU_MARK: &str = "<!-- page: menu -->";
const TRAIL_MARK: &str = "<!-- page: trail -->";
const NEIGHBOURS_MARK: &str = "<!-- page: neighbours -->";

/// How the class of a code block starts, before the name of its language.
const LANGUAGE_CLASS: &str = "language-";

/// How the name of the search index starts, before the mark mdBook adds to it.
const SEARCH_INDEX_NAME: &str = "searchindex";

/// The file the host shows for an address that leads nowhere.
const NOT_FOUND_FILE: &str = "404.html";

/// Where things are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    /// The Markdown of the guide.
    pub guide: PathBuf,
    /// What mdBook wrote.
    pub book: PathBuf,
    /// The files copied as they are: fonts, icons.
    pub static_files: PathBuf,
    /// The site to write. The one made before is removed first.
    pub site: PathBuf,
}

/// What the theme's marks become in one page.
struct PageParts {
    head: String,
    menu: String,
    trail: String,
    neighbours: String,
}

impl PageParts {
    /// What takes the place of `comment`: nothing, unless it is a mark.
    fn replacing(&self, comment: &str) -> &str {
        match comment {
            HEAD_MARK => &self.head,
            MENU_MARK => &self.menu,
            TRAIL_MARK => &self.trail,
            NEIGHBOURS_MARK => &self.neighbours,
            _ => "",
        }
    }
}

/// A page ready to write.
struct FinishedPage {
    source: String,
    site_file: String,
    html: String,
    targets: Vec<LinkTarget>,
    headings: BTreeSet<String>,
}

/// Writes the site, and returns the number of its pages.
///
/// # Errors
///
/// Any [`BuildError`]: nothing is written before every page is ready and every link checked.
pub fn write_site(places: &Places) -> Result<usize, BuildError> {
    let summary_path = places.guide.join(SUMMARY_FILE);
    let summary_text =
        fs::read_to_string(&summary_path).map_err(BuildError::of_file(&summary_path))?;
    let summary = Summary::parse(&summary_text)?;
    let pages = summary.read_pages(&places.guide)?;
    check_search_texts(&pages)?;

    let mut finished_pages = Vec::new();
    for (position, page) in pages.iter().enumerate() {
        let steps = trail_of(&summary, page);
        let parts = PageParts {
            head: head_of(page, &steps),
            menu: menu_of(&summary, &page.source),
            trail: visible_trail(&steps),
            neighbours: neighbours_of(&pages, position),
        };
        let site_file = site_file_of(&page.source);
        let finished = finish_page(places, &page.source, site_file, &parts)?;
        check_page(page, &finished.html)?;
        finished_pages.push(finished);
    }
    finished_pages.push(not_found_page(places, &summary)?);

    let files = check_links(places, &finished_pages)?;
    remove_site_made_before(&places.site)?;
    for page in &finished_pages {
        write_file(&places.site.join(&page.site_file), page.html.as_bytes())?;
    }
    copy_book_files(places, &files)?;
    copy_directory(&places.static_files, &places.site)?;
    for (name, content) in host_files(&pages) {
        write_file(&places.site.join(name), content.as_bytes())?;
    }
    Ok(pages.len())
}

/// The page of an address that leads nowhere: it has a menu, and is in none.
fn not_found_page(places: &Places, summary: &Summary) -> Result<FinishedPage, BuildError> {
    let path = places.guide.join(NOT_FOUND_SOURCE);
    let markdown = fs::read_to_string(&path).map_err(BuildError::of_file(&path))?;
    let search_text =
        SearchText::of_page(&markdown).ok_or_else(|| BuildError::MissingSearchText {
            source: NOT_FOUND_SOURCE.to_owned(),
        })?;
    let page = Page {
        source: NOT_FOUND_SOURCE.to_owned(),
        title: search_text.title.clone(),
        section_title: None,
        search_text,
    };
    let parts = PageParts {
        head: head_of(&page, &[]),
        menu: menu_of(summary, NOT_FOUND_SOURCE),
        trail: String::new(),
        neighbours: String::new(),
    };
    finish_page(places, NOT_FOUND_SOURCE, NOT_FOUND_FILE.to_owned(), &parts)
}

/// The page mdBook wrote for `source`, with its parts, its links and its colours.
fn finish_page(
    places: &Places,
    source: &str,
    site_file: String,
    parts: &PageParts,
) -> Result<FinishedPage, BuildError> {
    let path = places.book.join(generated_file_of(source));
    let generated = fs::read_to_string(&path).map_err(BuildError::of_file(&path))?;
    for mark in [HEAD_MARK, MENU_MARK, TRAIL_MARK, NEIGHBOURS_MARK] {
        if !generated.contains(mark) {
            return Err(BuildError::UnexpectedPage {
                source: source.to_owned(),
                missing: mark,
            });
        }
    }
    let mut finished = FinishedPage {
        source: source.to_owned(),
        site_file,
        html: String::with_capacity(generated.len()),
        targets: Vec::new(),
        headings: BTreeSet::new(),
    };
    let mut open_code = OpenCode::None;
    for piece in pieces(&generated) {
        match piece {
            Piece::Comment(comment) => finished.html.push_str(parts.replacing(comment)),
            Piece::Tag(tag) => {
                open_code = OpenCode::after(tag);
                finished
                    .headings
                    .extend(attribute(tag, "id").map(str::to_owned));
                let rewritten = with_site_links(source, tag, &mut finished.targets)?;
                finished.html.push_str(&rewritten);
            }
            Piece::Text(text) => finished.html.push_str(&open_code.write(text)),
        }
    }
    Ok(finished)
}

/// The code a text is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpenCode<'tag> {
    /// The text is no code.
    None,
    /// A name in a sentence or in a table.
    Name,
    /// An example, in this language.
    Example(&'tag str),
}

impl<'tag> OpenCode<'tag> {
    /// The code that `tag` opens, if any. mdBook writes what follows the fence of an example as
    /// classes: `language-rust no_run`.
    fn after(tag: &'tag str) -> OpenCode<'tag> {
        if !tag.starts_with("<code") {
            return OpenCode::None;
        }
        attribute(tag, "class")
            .and_then(|classes| {
                classes
                    .split(' ')
                    .find_map(|class| class.strip_prefix(LANGUAGE_CLASS))
            })
            .map_or(OpenCode::Name, OpenCode::Example)
    }

    /// `text` as it is written on the site: an example in colour, and a long name that can go to
    /// the next line after its type rather than in the middle of a word.
    fn write(self, text: &str) -> String {
        match self {
            OpenCode::None => text.to_owned(),
            OpenCode::Name => text.replace("::", "::<wbr>"),
            OpenCode::Example(language) => highlight(language, &unescape(text)),
        }
    }
}

/// Checks that every link leads to a page, a heading of it or a file, and returns the files of
/// mdBook that the pages use.
fn check_links(places: &Places, pages: &[FinishedPage]) -> Result<BTreeSet<String>, BuildError> {
    let headings_by_source: BTreeMap<&str, &BTreeSet<String>> = pages
        .iter()
        .map(|page| (page.source.as_str(), &page.headings))
        .collect();
    let mut book_files = BTreeSet::new();
    for page in pages {
        for target in &page.targets {
            let broken_link = |target_name: &str| BuildError::BrokenLink {
                source: page.source.clone(),
                target: target_name.to_owned(),
            };
            match target {
                LinkTarget::Elsewhere => {}
                LinkTarget::File { path } => {
                    // The way home is written `/` in the theme.
                    let is_home = path.is_empty();
                    if is_home || places.static_files.join(path).is_file() {
                        continue;
                    }
                    if !places.book.join(path).is_file() {
                        return Err(broken_link(path));
                    }
                    book_files.insert(path.clone());
                }
                LinkTarget::Page { source, fragment } => {
                    let headings = headings_by_source
                        .get(source.as_str())
                        .ok_or_else(|| broken_link(source))?;
                    check_fragment(page, source, fragment.as_deref(), headings)?;
                }
            }
        }
    }
    Ok(book_files)
}

fn check_fragment(
    page: &FinishedPage,
    target_source: &str,
    fragment: Option<&str>,
    headings: &BTreeSet<String>,
) -> Result<(), BuildError> {
    match fragment {
        Some(heading) if !headings.contains(heading) => Err(BuildError::BrokenFragment {
            source: page.source.clone(),
            target: format!("{target_source}#{heading}"),
        }),
        _ => Ok(()),
    }
}

/// Empties the place of the site. A directory that holds anything but a site is left as it is: a
/// wrong argument must not cost a directory of the reader.
fn remove_site_made_before(site: &Path) -> Result<(), BuildError> {
    if !site.exists() {
        return Ok(());
    }
    let mut listed = fs::read_dir(site).map_err(BuildError::of_file(site))?;
    let is_empty = listed.next().is_none();
    if !is_empty && !site.join(DOMAIN_FILE).is_file() {
        return Err(BuildError::NotASite {
            path: site.to_path_buf(),
        });
    }
    fs::remove_dir_all(site).map_err(BuildError::of_file(site))
}

/// Copies the files of mdBook that the pages use, the search index with the addresses of the site.
fn copy_book_files(places: &Places, files: &BTreeSet<String>) -> Result<(), BuildError> {
    for file in files {
        let book_file = places.book.join(file);
        let site_file = places.site.join(file);
        let content = fs::read(&book_file).map_err(BuildError::of_file(&book_file))?;
        if !file.starts_with(SEARCH_INDEX_NAME) {
            write_file(&site_file, &content)?;
            continue;
        }
        let index = String::from_utf8_lossy(&content);
        let with_addresses =
            with_site_addresses(&index).ok_or_else(|| BuildError::UnexpectedPage {
                source: file.clone(),
                missing: "list of addresses",
            })?;
        write_file(&site_file, with_addresses.as_bytes())?;
    }
    Ok(())
}

fn copy_directory(source: &Path, destination: &Path) -> Result<(), BuildError> {
    for listed in fs::read_dir(source).map_err(BuildError::of_file(source))? {
        let entry = listed.map_err(BuildError::of_file(source))?;
        let entry_path = entry.path();
        let entry_destination = destination.join(entry.file_name());
        if entry_path.is_dir() {
            copy_directory(&entry_path, &entry_destination)?;
            continue;
        }
        let content = fs::read(&entry_path).map_err(BuildError::of_file(&entry_path))?;
        write_file(&entry_destination, &content)?;
    }
    Ok(())
}

/// Writes a file, and the directories that lead to it.
fn write_file(path: &Path, content: &[u8]) -> Result<(), BuildError> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).map_err(BuildError::of_file(directory))?;
    }
    fs::write(path, content).map_err(BuildError::of_file(path))
}
