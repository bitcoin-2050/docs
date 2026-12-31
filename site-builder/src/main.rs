// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! `site-builder <guide> <book> <static files> <site>`: see the library. `build.sh` runs it after
//! mdBook.

use std::path::PathBuf;
use std::process::ExitCode;

use bitcoin2050_docs_site_builder::site::{Places, write_site};

const USAGE: &str = "usage: bitcoin2050-docs-site-builder <guide> <book> <static files> <site>";

fn main() -> ExitCode {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let Ok([guide, book, static_files, site]) = <[PathBuf; 4]>::try_from(arguments) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let places = Places {
        guide,
        book,
        static_files,
        site,
    };
    match write_site(&places) {
        Ok(page_count) => {
            println!("{page_count} pages in {}", places.site.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("the site is not built: {error}");
            ExitCode::FAILURE
        }
    }
}
