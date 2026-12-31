// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! A whole site, from a small guide and the pages mdBook would write for it.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test code: a failing unwrap or index is the test failure, with its location"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use bitcoin2050_docs_site_builder::error::BuildError;
use bitcoin2050_docs_site_builder::site::{Places, write_site};
use serde_json::Value;

const SUMMARY: &str = "\
# Guide

- [Introduction](README.md)
- [script](script/README.md)
  - [Errors](script/errors.md)
";

/// mdBook writes a mark of its own, U+00BB, between a page and its heading.
const SEARCH_INDEX: &str = "window.search = Object.assign(window.search, JSON.parse('\
    {\"doc_urls\":[\"index.html#guide\",\"script/errors.html#errors\"],\
    \"index\":{\"breadcrumbs\":\"script \u{bb} Errors\"}}'));";

fn title_of(source: &str) -> String {
    format!("The page written in {source}, for a test")
}

fn description_of(source: &str) -> String {
    format!(
        "What {source} says of itself {}.",
        "to someone who looks for it ".repeat(3)
    )
}

/// The text of a page long enough to be one.
fn long_text() -> String {
    "A page has something to say. ".repeat(20)
}

/// A guide in a directory of its own, removed at the end of the test.
struct SmallGuide {
    root: PathBuf,
}

impl SmallGuide {
    /// The guide of the test `name`, whose errors page holds `errors_content`.
    fn new(name: &str, errors_content: &str) -> SmallGuide {
        let directory = format!("docs-site-{}-{name}", std::process::id());
        let guide = SmallGuide {
            root: std::env::temp_dir().join(directory),
        };
        guide.write("guide/SUMMARY.md", SUMMARY);
        for source in [
            "README.md",
            "script/README.md",
            "script/errors.md",
            "404.md",
        ] {
            let (title, description) = (title_of(source), description_of(source));
            let text =
                format!("<!-- title: {title} -->\n<!-- description: {description} -->\n# Title\n");
            guide.write(&format!("guide/{source}"), &text);
        }
        guide.write_page(
            "index.html",
            "",
            "<a href=\"script/README.html\">script</a>",
        );
        guide.write_page(
            "script/index.html",
            "../",
            "<a href=\"../index.html\">home</a>",
        );
        guide.write_page("script/errors.html", "../", errors_content);
        guide.write_page("404.html", "", "nothing");
        guide.write("book/guide.css", "a {}");
        guide.write("book/unused.js", "");
        guide.write("book/searchindex-1.js", SEARCH_INDEX);
        guide.write("static/logo.svg", "<svg/>");
        guide
    }

    fn write(&self, path: &str, content: &str) {
        let file = self.root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }

    /// A page as mdBook fills the template of the theme.
    fn write_page(&self, file: &str, to_root: &str, content: &str) {
        self.write_page_saying(file, to_root, content, &long_text());
    }

    fn write_page_saying(&self, file: &str, to_root: &str, content: &str, text: &str) {
        let html = format!(
            "<head><!-- page: head --><link href=\"{to_root}guide.css\"></head>\n\
             <a href=\"/\"><img src=\"/logo.svg\"></a><!-- page: menu --><!-- page: trail -->\n\
             <article><h1 id=\"title\">Title</h1>{content}<p>{text}</p></article>\n\
             <!-- page: neighbours --><!-- a note -->\n\
             <dialog data-search-index=\"{to_root}searchindex-1.js\"></dialog>\n"
        );
        self.write(&format!("book/{file}"), &html);
    }

    fn places(&self) -> Places {
        Places {
            guide: self.root.join("guide"),
            book: self.root.join("book"),
            static_files: self.root.join("static"),
            site: self.root.join("site"),
        }
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root.join("site").join(path)).unwrap()
    }
}

impl Drop for SmallGuide {
    fn drop(&mut self) {
        // The test has its verdict: what could not be removed is left to the system.
        drop(fs::remove_dir_all(&self.root));
    }
}

fn every_file(directory: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for listed in fs::read_dir(directory).unwrap() {
        let path = listed.unwrap().path();
        if path.is_dir() {
            files.extend(every_file(&path));
        } else {
            files.insert(path.clone(), fs::read(&path).unwrap());
        }
    }
    files
}

#[test]
fn passing_every_page_is_written_at_its_address() {
    let guide = SmallGuide::new(
        "addresses",
        "<code class=\"language-rust no_run\">let</code>",
    );
    assert_eq!(write_site(&guide.places()).unwrap(), 3);

    let home = guide.read("index.html");
    assert!(home.contains("<a href=\"/script/\">script</a>"));
    assert!(home.contains("<link href=\"/guide.css\">"));
    let errors = guide.read("script/errors/index.html");
    assert!(errors.contains(&format!("<title>{}</title>", title_of("script/errors.md"))));
    assert!(errors.contains(&format!(
        "content=\"{}\"",
        description_of("script/errors.md")
    )));
    assert!(errors.contains("href=\"https://docs.bitcoin2050.org/script/errors/\""));
    assert!(errors.contains("<a href=\"/script/errors/\" aria-current=\"page\">Errors</a>"));
    assert!(errors.contains("<span class=\"token-keyword\">let</span>"));
    assert_eq!(guide.read("CNAME"), "docs.bitcoin2050.org\n");
    assert!(guide.read("404.html").contains("content=\"noindex\""));
}

#[test]
fn breaking_a_link_that_leads_nowhere_stops_the_build() {
    let broken = |name: &str, content: &str| {
        let guide = SmallGuide::new(name, content);
        let error = write_site(&guide.places()).unwrap_err();
        assert!(!guide.root.join("site").exists());
        error.to_string()
    };
    assert_eq!(
        broken("no-page", "<a href=\"gone.html\">x</a>"),
        "script/errors.md: a link leads to script/gone.md, which is nothing"
    );
    assert_eq!(
        broken("no-heading", "<a href=\"../index.html#gone\">x</a>"),
        "script/errors.md: a link leads to README.md#gone, but that page has no such heading"
    );
    assert_eq!(
        broken("no-file", "<img src=\"gone.png\">"),
        "script/errors.md: a link leads to script/gone.png, which is nothing"
    );
    assert_eq!(
        broken("above", "<a href=\"../../up.html\">x</a>"),
        "script/errors.md: a link leads to ../../up.html, which is nothing"
    );
}

#[test]
fn breaking_a_directory_that_is_no_site_is_never_removed() {
    let guide = SmallGuide::new("precious", "");
    guide.write("site/precious.txt", "years of work");
    let error = write_site(&guide.places()).unwrap_err();
    assert!(matches!(error, BuildError::NotASite { .. }), "{error}");
    assert_eq!(guide.read("precious.txt"), "years of work");
}

#[test]
fn neutral_links_elsewhere_and_to_the_same_page_stay() {
    let content = "<a href=\"https://example.org/a.html\">x</a><a href=\"#title\">y</a>";
    let guide = SmallGuide::new("neutral", content);
    write_site(&guide.places()).unwrap();
    assert!(guide.read("script/errors/index.html").contains(content));
}

/// `SignatureHashError::InputIndexOutOfRange` is wider than a column: it breaks after its type, and
/// what a reader copies stays the same.
#[test]
fn derived_a_long_name_breaks_after_its_type_only() {
    let content = "<code>Error::Variant</code> a::b <pre><code class=\"language-text\">c::d</code>";
    let guide = SmallGuide::new("long-name", content);
    write_site(&guide.places()).unwrap();
    let page = guide.read("script/errors/index.html");
    assert!(page.contains("<code>Error::<wbr>Variant</code> a::b <pre>"));
    assert!(page.contains(">c::d</code>"));
}

/// The search gives the addresses of the site, not the files of mdBook.
#[test]
fn inverse_the_search_leads_to_the_pages_of_the_site() {
    let guide = SmallGuide::new("search", "");
    write_site(&guide.places()).unwrap();
    let index = guide.read("searchindex-1.js");
    assert!(index.contains(r#""doc_urls":["/#guide","/script/errors/#errors"],"index""#));
    assert!(index.contains("script | Errors"));
}

#[test]
fn derived_the_site_holds_its_pages_and_what_they_use_and_nothing_else() {
    let guide = SmallGuide::new("derived", "");
    write_site(&guide.places()).unwrap();
    let first = every_file(&guide.root.join("site"));
    assert!(!first.keys().any(|path| path.ends_with("unused.js")));
    for (path, content) in &first {
        assert!(
            !String::from_utf8_lossy(content).contains("<!--"),
            "{}",
            path.display()
        );
    }
    let sitemap = guide.read("sitemap.xml");
    assert_eq!(sitemap.matches("<loc>").count(), 3);
    assert!(!sitemap.contains("404"));

    // Built again over itself: the same bytes.
    write_site(&guide.places()).unwrap();
    assert_eq!(every_file(&guide.root.join("site")), first);
}

/// The structured data of a page, as a search engine reads it.
fn structured_data_of(html: &str) -> Value {
    let (_, after_opening) = html
        .split_once("<script type=\"application/ld+json\">")
        .unwrap();
    serde_json::from_str(after_opening.split_once("</script>").unwrap().0).unwrap()
}

#[test]
fn passing_the_structured_data_says_what_the_page_shows() {
    let guide = SmallGuide::new("structured", "");
    write_site(&guide.places()).unwrap();
    let html = guide.read("script/errors/index.html");
    let data = structured_data_of(&html);

    let article = &data["@graph"][0];
    assert_eq!(article["@type"], "TechArticle");
    assert_eq!(article["headline"], title_of("script/errors.md"));
    assert_eq!(article["description"], description_of("script/errors.md"));
    assert_eq!(article["author"]["name"], "Mounir R'Quiba");
    assert_eq!(article["publisher"]["name"], "Bitcoin 2050");
    assert_eq!(article["inLanguage"], "en");

    let origin = "https://docs.bitcoin2050.org";
    let steps = &data["@graph"][1]["itemListElement"];
    let shown = [
        ("Documentation", "/"),
        ("script", "/script/"),
        ("Errors", "/script/errors/"),
    ];
    for (index, (name, address)) in shown.into_iter().enumerate() {
        assert_eq!(steps[index]["position"], index + 1);
        assert_eq!(steps[index]["name"], name);
        assert_eq!(steps[index]["item"], format!("{origin}{address}"));
    }
    assert!(
        html.contains(
            "<li><a href=\"/script/\">script</a></li><li aria-current=\"page\">Errors</li>"
        )
    );
}

/// The first page is the root of the trail: it has none. The page of a wrong address is no article.
#[test]
fn neutral_a_page_without_a_trail_claims_none() {
    let guide = SmallGuide::new("no-trail", "");
    write_site(&guide.places()).unwrap();
    let home = guide.read("index.html");
    assert!(!home.contains("BreadcrumbList") && !home.contains("class=\"trail\""));
    assert!(!guide.read("404.html").contains("application/ld+json"));
}

/// Why the site of `guide` is not built.
fn refusal_of(guide: &SmallGuide) -> String {
    write_site(&guide.places()).unwrap_err().to_string()
}

/// The start of an errors page whose title for the search engines is `title`.
fn errors_page_titled(title: &str) -> String {
    let description = description_of("script/errors.md");
    format!("<!-- title: {title} -->\n<!-- description: {description} -->\n# Title\n")
}

#[test]
fn breaking_two_pages_with_one_title_stop_the_build() {
    let guide = SmallGuide::new("same-title", "");
    let title = title_of("README.md");
    guide.write("guide/script/errors.md", &errors_page_titled(&title));
    assert_eq!(
        refusal_of(&guide),
        format!("script/errors.md: another page already says: {title}")
    );
}

#[test]
fn breaking_a_title_that_says_too_little_stops_the_build() {
    let guide = SmallGuide::new("short-title", "");
    guide.write("guide/script/errors.md", &errors_page_titled("Errors"));
    assert_eq!(
        refusal_of(&guide),
        "script/errors.md: 6 characters is too short or too long: Errors"
    );
}

#[test]
fn breaking_a_page_whose_text_needs_a_script_stops_the_build() {
    let guide = SmallGuide::new("no-text", "");
    guide.write_page_saying("script/errors.html", "../", "", "Loading.");
    assert_eq!(
        refusal_of(&guide),
        "script/errors.md: the page has no text that shows without a script"
    );
}

#[test]
fn breaking_a_page_with_two_main_headings_stops_the_build() {
    let guide = SmallGuide::new("two-headings", "<h1>Another</h1>");
    assert_eq!(
        refusal_of(&guide),
        "script/errors.md: the page has no single main heading"
    );
}
