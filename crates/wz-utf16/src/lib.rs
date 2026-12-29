//! UTF-16 counters for [wz]
//!
//! [wz]: https://crates.io/crates/wz
#![no_std]

pub mod be;
pub mod le;

use wz_core::{
    BytesCollector, CharsCollector, Counter, LinesCollector, MaxLineLengthCollector, WordsCollector,
};

/// Byte order of the source code units.
#[derive(Clone, Copy, Debug)]
pub enum ByteOrder {
    BigEndian,
    LittleEndian,
}

/// Metrics to write to the collector.
#[derive(Clone, Copy, Debug, Default)]
pub struct Metrics {
    pub bytes: bool,
    pub characters: bool,
    pub lines: bool,
    pub words: bool,
    pub max_line_length: bool,
}

/// Counts a UTF-16 stream without requiring chunk boundaries to align with
/// code units or surrogate pairs. A leading BOM contributes only to the byte
/// count. Unpaired surrogates and a trailing partial unit each count as a
/// replacement character.
#[derive(Clone, Debug)]
pub struct Utf16 {
    order: ByteOrder,
    line_break: u16,
    metrics: Metrics,
    first_unit: bool,
    trailing_byte: Option<u8>,
    high_surrogate: bool,
    bytes: usize,
    characters: usize,
    lines: usize,
    words: usize,
    in_word: bool,
    line_length: usize,
    longest_line: usize,
}

impl Utf16 {
    pub fn new(order: ByteOrder, line_break: u8, metrics: Metrics) -> Self {
        Self {
            order,
            line_break: u16::from(line_break),
            metrics,
            first_unit: true,
            trailing_byte: None,
            high_surrogate: false,
            bytes: 0,
            characters: 0,
            lines: 0,
            words: 0,
            in_word: false,
            line_length: 0,
            longest_line: 0,
        }
    }

    fn count_unit(&mut self, pair: [u8; 2]) {
        let unit = match self.order {
            ByteOrder::BigEndian => u16::from_be_bytes(pair),
            ByteOrder::LittleEndian => u16::from_le_bytes(pair),
        };
        if self.first_unit {
            self.first_unit = false;
            if unit == 0xfeff {
                return;
            }
        }

        if self.high_surrogate {
            self.high_surrogate = false;
            if matches!(unit, 0xdc00..=0xdfff) {
                // Every supplementary character is outside the ASCII separators.
                self.count_character(unit);
                return;
            }
            self.count_character(0xfffd);
        }
        if matches!(unit, 0xd800..=0xdbff) {
            self.high_surrogate = true;
        } else {
            self.count_character(unit);
        }
    }

    fn count_character(&mut self, unit: u16) {
        self.characters += 1;

        // Match the ASCII isspace boundaries used by the UTF-8 counter.
        let in_word = !matches!(unit, 0x09..=0x0d | 0x20);
        self.words += usize::from(in_word && !self.in_word);
        self.in_word = in_word;

        if unit == self.line_break {
            self.lines += 1;
            self.longest_line = self.longest_line.max(self.line_length);
            self.line_length = 0;
        } else {
            self.line_length += 1;
        }
    }
}

impl<T> Counter<T> for Utf16
where
    T: BytesCollector + CharsCollector + LinesCollector + WordsCollector + MaxLineLengthCollector,
{
    fn count(&mut self, input: &[u8]) {
        self.bytes += input.len();
        if !(self.metrics.characters
            || self.metrics.lines
            || self.metrics.words
            || self.metrics.max_line_length)
        {
            return;
        }
        let mut input = input;
        if let Some(first) = self.trailing_byte {
            let Some((&second, remaining)) = input.split_first() else {
                return;
            };
            self.count_unit([first, second]);
            self.trailing_byte = None;
            input = remaining;
        }

        while let [first, second, remaining @ ..] = input {
            self.count_unit([*first, *second]);
            input = remaining;
        }
        self.trailing_byte = input.first().copied();
    }

    fn output(&self, collector: &mut T) {
        let mut counts = self.clone();
        if self.high_surrogate {
            counts.count_character(0xfffd);
        }
        if self.trailing_byte.is_some() {
            counts.count_character(0xfffd);
        }

        if self.metrics.bytes {
            BytesCollector::collect(collector, counts.bytes);
        }
        if self.metrics.characters {
            CharsCollector::collect(collector, counts.characters);
        }
        if self.metrics.lines {
            LinesCollector::collect(collector, counts.lines);
        }
        if self.metrics.words {
            WordsCollector::collect(collector, counts.words);
        }
        if self.metrics.max_line_length {
            MaxLineLengthCollector::collect(collector, counts.longest_line.max(counts.line_length));
        }
    }
}
