//! Writes the website (rattleyard.example) from the registry index: a searchable
//! front page, a page per application and a page per program it can replace.
//! The text on them is put together from the registry's facts, so people who
//! search for "Chrome alternative in Rattle" get a true answer that stays current.
//! Plain files, so any static host can serve them.
//!
//!   rattleyard-site <index.json> <out-dir>

#[path = "rattleyard-site/about.rs"]
mod about;
#[path = "rattleyard-site/alternatives.rs"]
mod alternatives;
#[path = "rattleyard-site/app_page.rs"]
mod app_page;
#[path = "rattleyard-site/cards.rs"]
mod cards;
#[path = "rattleyard-site/data_files.rs"]
mod data_files;
#[path = "rattleyard-site/downloads.rs"]
mod downloads;
#[path = "rattleyard-site/generate.rs"]
mod generate;
#[path = "rattleyard-site/get_page.rs"]
mod get_page;
#[path = "rattleyard-site/home.rs"]
mod home;
#[path = "rattleyard-site/layout.rs"]
mod layout;
#[path = "rattleyard-site/people.rs"]
mod people;
#[path = "rattleyard-site/pictures.rs"]
mod pictures;
#[path = "rattleyard-site/rattleyard.rs"]
mod rattleyard;
#[path = "rattleyard-site/shelves.rs"]
mod shelves;
#[path = "rattleyard-site/star_chart.rs"]
mod star_chart;
#[path = "rattleyard-site/static_files.rs"]
mod static_files;
#[cfg(test)]
#[path = "rattleyard-site/test_support.rs"]
mod test_support;
#[path = "rattleyard-site/text.rs"]
mod text;

use generate::build;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (index, out, web) = match args.as_slice() {
        [index, out] => (index, out, None),
        [index, out, web] => (index, out, Some(Path::new(web))),
        _ => {
            eprintln!("usage: rattleyard-site <index.json> <out-dir> [<site-web package dir>]");
            return ExitCode::FAILURE;
        }
    };
    match build(Path::new(index), Path::new(out), web) {
        Ok(n) => {
            println!("wrote {n} pages to {out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
