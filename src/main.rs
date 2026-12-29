//! # Wortzahl! Count words **fast**
//!
//! `wz` is a faster alternative to GNU wc with Unicode support and human-readable
//! output, written in Rust
//!
//! ![wz](resources/wz.png)
//! # Installation
//!
//! ## Cargo
//!
//! ```sh
//! # Latest release
//! cargo install wz
//! # Latest commit
//! cargo install --git https://github.com/Altair-Bueno/wz.git
//! ```
//!
//! # Features
//!
//! ## It's fast!
//!
//! `wz` is heavily optimized for performance. Even if you are counting
//! multiple files, thanks to [rayon]. [Just look at the benchmarks](BENCH.md)
//!
//! ## Human readable and machine readable formats
//!
//! Output the results on a nice table, or pipe them to another program
//! that reads JSON. Stop messing with `sed` and `awk`!
//!
//! ```sh
//! $ wz *(.) --output json | jq .total.lines
//! 1470
//! ```
//!
//! ## Multiple encoding support
//!
//! UTF-8 is the default. Use `--encoding utf16le` or `--encoding utf16be` to
//! count UTF-16 files in the corresponding byte order. A leading byte order mark
//! is included in the byte count. Character and line-length counts start after it.
//! Malformed input units count as replacement characters.
//!
//! ## Multiple line breaks support
//!
//! Got a file from an old Macintosh? Change the line break to carriage
//! returns (`'\r'`)
//!
//! ```sh
//! wz macintosh.txt -n cr
//! ```
//!
//! # Performance
//!
//! See [BENCH.md](BENCH.md)
//!
//! # Usage
//!
//! Run `wz --help` to see the full list of options
//!
//! [rayon]: https://crates.io/crates/rayon
//!

use std::{error::Error, io::stdout};

use wz_fmt::{
    json::Json,
    table::{Table, TableStyle},
    Output,
};
mod builder;
mod run;
mod sheath;

fn main() -> Result<(), Box<dyn Error>> {
    let config = wz_conf::load();
    match config.output {
        wz_conf::Format::Json => {
            let json: Json = crate::run::run(config);
            json.to_writer((), stdout())?;
        }
        style => {
            let style = match style {
                wz_conf::Format::Ascii => TableStyle::Ascii,
                wz_conf::Format::Psql => TableStyle::Psql,
                wz_conf::Format::Markdown => TableStyle::Markdown,
                wz_conf::Format::Rounded => TableStyle::Rounded,
                wz_conf::Format::Extended => TableStyle::Extended,
                wz_conf::Format::Json => unreachable!(),
            };
            let options = wz_fmt::table::TableOptions { style };
            let table: Table = crate::run::run(config);
            table.to_writer(options, stdout())?;
        }
    };
    Ok(())
}
