use wz_core::{
    BytesCollector, CharsCollector, Counter, LinesCollector, MaxLineLengthCollector, WordsCollector,
};
use wz_utf16::{ByteOrder, Metrics, Utf16};

#[derive(Debug, Default, PartialEq)]
struct Counts {
    bytes: usize,
    characters: usize,
    lines: usize,
    words: usize,
    max_line_length: usize,
}

macro_rules! collect_field {
    ($trait:ident, $field:ident) => {
        impl $trait for Counts {
            fn collect(&mut self, value: usize) {
                self.$field = value;
            }
        }
    };
}

collect_field!(BytesCollector, bytes);
collect_field!(CharsCollector, characters);
collect_field!(LinesCollector, lines);
collect_field!(WordsCollector, words);
collect_field!(MaxLineLengthCollector, max_line_length);

fn encode(units: impl IntoIterator<Item = u16>, order: ByteOrder) -> Vec<u8> {
    units
        .into_iter()
        .flat_map(|unit| match order {
            ByteOrder::LittleEndian => unit.to_le_bytes(),
            ByteOrder::BigEndian => unit.to_be_bytes(),
        })
        .collect()
}

fn count<'a>(order: ByteOrder, chunks: impl IntoIterator<Item = &'a [u8]>) -> Counts {
    let metrics = Metrics {
        bytes: true,
        characters: true,
        lines: true,
        words: true,
        max_line_length: true,
    };
    let counter = &mut Utf16::new(order, b'\n', metrics) as &mut dyn Counter<Counts>;
    for chunk in chunks {
        counter.count(chunk);
    }
    let mut counts = Counts::default();
    counter.output(&mut counts);
    counts
}

#[test]
fn counts_both_byte_orders_at_every_chunk_boundary() {
    let expected = Counts {
        bytes: 18,
        characters: 7,
        lines: 1,
        words: 3,
        max_line_length: 4,
    };
    for order in [ByteOrder::BigEndian, ByteOrder::LittleEndian] {
        let bytes = encode("\u{feff}A🙂 b\n漢\u{feff}".encode_utf16(), order);
        for split in 0..=bytes.len() {
            let (prefix, suffix) = bytes.split_at(split);
            assert_eq!(
                count(order, [prefix, &[], suffix]),
                expected,
                "split at {split}"
            );
        }
        assert_eq!(count(order, bytes.chunks(1)), expected);
    }
}

#[test]
fn counts_malformed_units_as_replacement_characters() {
    for order in [ByteOrder::BigEndian, ByteOrder::LittleEndian] {
        let mut bytes = encode([0xd800, 0x0a, 0xdc00, 0xd800], order);
        bytes.push(0x41);
        let counts = count(order, bytes.chunks(1));
        assert_eq!(
            counts,
            Counts {
                bytes: 9,
                characters: 5,
                lines: 1,
                words: 2,
                max_line_length: 3,
            }
        );
    }
}

#[test]
fn reports_zero_text_for_an_empty_stream_or_just_a_bom() {
    for order in [ByteOrder::BigEndian, ByteOrder::LittleEndian] {
        assert_eq!(count(order, [&[][..]]), Counts::default());
        let bom = encode([0xfeff], order);
        assert_eq!(
            count(order, [&bom[..]]),
            Counts {
                bytes: 2,
                ..Counts::default()
            }
        );
    }
}
