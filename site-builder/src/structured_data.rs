// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! What a page says of itself in the vocabulary of schema.org, for search engines: an article, who
//! wrote it, and where it is. Only what is true and on the page: no rating, no review, no date.

use serde_json::{Value, json};

use crate::address::{SITE_ORIGIN, canonical_address_of};
use crate::guide::Page;
use crate::trail::Step;

/// The type of the script that holds the data.
pub const DATA_TYPE: &str = "application/ld+json";
/// The language of the guide.
pub const LANGUAGE: &str = "en";

const AUTHOR: &str = "Mounir R'Quiba";
const PUBLISHER: &str = "Bitcoin 2050";
const PUBLISHER_ADDRESS: &str = "https://bitcoin2050.org";
/// The icon of the project, one of the files of the theme.
const LOGO_PATH: &str = "/icon-512.png";

/// The script that holds the data of `page`, which `steps` lead to.
#[must_use]
pub fn structured_data(page: &Page, steps: &[Step]) -> String {
    let mut graph = vec![article(page)];
    // A trail of one step says nothing: the first page has none.
    if !steps.is_empty() {
        graph.push(breadcrumbs(steps));
    }
    let data = json!({ "@context": "https://schema.org", "@graph": graph });
    // In a script, `<` could close it: JSON has another way to write it.
    let text = data.to_string().replace('<', "\\u003c");
    format!("<script type=\"{DATA_TYPE}\">{text}</script>")
}

fn article(page: &Page) -> Value {
    let address = canonical_address_of(&page.source);
    json!({
        "@type": "TechArticle",
        "headline": page.search_text.title,
        "description": page.search_text.description,
        "url": address,
        "mainEntityOfPage": address,
        "inLanguage": LANGUAGE,
        "author": {
            "@type": "Person",
            "name": AUTHOR,
            "url": PUBLISHER_ADDRESS,
        },
        "publisher": {
            "@type": "Organization",
            "name": PUBLISHER,
            "url": PUBLISHER_ADDRESS,
            "logo": {
                "@type": "ImageObject",
                "url": format!("{SITE_ORIGIN}{LOGO_PATH}"),
            },
        },
    })
}

fn breadcrumbs(steps: &[Step]) -> Value {
    let items: Vec<Value> = steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            json!({
                "@type": "ListItem",
                "position": index + 1,
                "name": step.name,
                "item": format!("{SITE_ORIGIN}{}", step.address),
            })
        })
        .collect();
    json!({ "@type": "BreadcrumbList", "itemListElement": items })
}
