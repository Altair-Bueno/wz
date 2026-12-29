<!-- cargo-sync-readme start -->

# Wortzahl! Count words **fast**

`wz` is a faster alternative to GNU wc with Unicode support and human-readable
output, written in Rust

![wz](resources/wz.png)
# Installation

## Cargo

```sh
cargo install wz
cargo install --git https://github.com/Altair-Bueno/wz.git
```

# Features

## It's fast!

`wz` is heavily optimized for performance. Even if you are counting
multiple files, thanks to [rayon]. [Just look at the benchmarks](BENCH.md)

## Human readable and machine readable formats

Output the results on a nice table, or pipe them to another program
that reads JSON. Stop messing with `sed` and `awk`!

```sh
$ wz *(.) --output json | jq .total.lines
1470
```

## Multiple encoding support

UTF-8 is the default. Use `--encoding utf16le` or `--encoding utf16be` to
count UTF-16 files in the corresponding byte order. A leading byte order mark
is included in the byte count. Character and line-length counts start after it.
Malformed input units count as replacement characters.

## Multiple line breaks support

Got a file from an old Macintosh? Change the line break to carriage
returns (`'\r'`)

```sh
wz macintosh.txt -n cr
```

# Performance

See [BENCH.md](BENCH.md)

# Usage

Run `wz --help` to see the full list of options

[rayon]: https://crates.io/crates/rayon


<!-- cargo-sync-readme end -->
