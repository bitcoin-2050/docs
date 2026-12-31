// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! What a page says of itself to browsers and search engines.

use crate::address::canonical_address_of;
use crate::guide::Page;
use crate::html::escape;
use crate::structured_data::structured_data;
use crate::trail::Step;

/// The name of the site, beside a link to one of its pages.
const SITE_NAME: &str = "Bitcoin 2050";
/// The picture shown with a link to a page: the one of the website.
const PREVIEW_IMAGE: &str = "https://bitcoin2050.org/og.png";

/// The page shown for an address that leads nowhere.
pub const NOT_FOUND_SOURCE: &str = "404.md";

/// The tags of the head that belong to `page` alone, which `steps` lead to.
#[must_use]
pub fn head_of(page: &Page, steps: &[Step]) -> String {
    let title = escape(&page.search_text.title);
    let description = escape(&page.search_text.description);
    let mut tags = vec![
        format!("<title>{title}</title>"),
        format!("<meta name=\"description\" content=\"{description}\">"),
    ];
    if page.source == NOT_FOUND_SOURCE {
        tags.push("<meta name=\"robots\" content=\"noindex\">".to_owned());
        return tags.join("\n    ");
    }
    let address = canonical_address_of(&page.source);
    tags.push(format!("<link rel=\"canonical\" href=\"{address}\">"));
    for (property, content) in [
        ("og:type", "article"),
        ("og:site_name", SITE_NAME),
        ("og:title", title.as_str()),
        ("og:description", description.as_str()),
        ("og:url", address.as_str()),
        ("og:image", PREVIEW_IMAGE),
    ] {
        tags.push(format!(
            "<meta property=\"{property}\" content=\"{content}\">"
        ));
    }
    tags.push("<meta name=\"twitter:card\" content=\"summary_large_image\">".to_owned());
    tags.push(structured_data(page, steps));
    tags.join("\n    ")
}
