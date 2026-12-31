// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The files that the host and the search engines read, beside the pages.

use std::fmt::Write as _;

use crate::address::{SITE_ORIGIN, canonical_address_of};
use crate::guide::Page;

/// The file that holds the domain of the site, for GitHub Pages.
pub const DOMAIN_FILE: &str = "CNAME";

/// The files, each with its name: the domain of the site and `.nojekyll` for GitHub Pages, which
/// then serves every file as it is; the list of the pages, and where it is.
#[must_use]
pub fn host_files(pages: &[Page]) -> Vec<(&'static str, String)> {
    let domain = SITE_ORIGIN.trim_start_matches("https://");
    vec![
        (DOMAIN_FILE, format!("{domain}\n")),
        (".nojekyll", String::new()),
        ("sitemap.xml", sitemap(pages)),
        (
            "robots.txt",
            format!("User-agent: *\nAllow: /\nSitemap: {SITE_ORIGIN}/sitemap.xml\n"),
        ),
    ]
}

fn sitemap(pages: &[Page]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for page in pages {
        let address = canonical_address_of(&page.source);
        // Writing to a `String` cannot fail.
        let _written = writeln!(xml, "  <url><loc>{address}</loc></url>");
    }
    xml.push_str("</urlset>\n");
    xml
}
