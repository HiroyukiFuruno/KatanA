use egui::FontDefinitions;
use skrifa::{FontRef, MetadataProvider, string::StringId};

const NAME_RECORD_LENGTH: usize = 12;
const NAME_HEADER_LENGTH: usize = 6;
const NAME_COUNT_HIGH_OFFSET: usize = 2;
const NAME_COUNT_LOW_OFFSET: usize = 3;
const STORAGE_OFFSET_HIGH_OFFSET: usize = 4;
const STORAGE_OFFSET_LOW_OFFSET: usize = 5;
const FAMILY_NAME_ID: u16 = 1;
const TYPOGRAPHIC_FAMILY_NAME_ID: u16 = 16;
const SUBFAMILY_NAME_ID: u16 = 17;
const PLATFORM_UNICODE: u16 = 3;
const LANGUAGE_HIGH_OFFSET: usize = 4;
const LANGUAGE_LOW_OFFSET: usize = 5;
const NAME_ID_HIGH_OFFSET: usize = 6;
const NAME_ID_LOW_OFFSET: usize = 7;
const LENGTH_HIGH_OFFSET: usize = 8;
const LENGTH_LOW_OFFSET: usize = 9;
const STRING_OFFSET_HIGH_OFFSET: usize = 10;
const STRING_OFFSET_LOW_OFFSET: usize = 11;
const LANGUAGE_HIGH_BYTE: u8 = 0x04;
const ENGLISH_LANGUAGE_LOW_BYTE: u8 = 0x09;
const JAPANESE_LANGUAGE_LOW_BYTE: u8 = 0x11;
const UTF16_HIGH_BYTE: u8 = 0;
const JAPANESE_DAY_HIGH_BYTE: u8 = 0x65;
const JAPANESE_DAY_LOW_BYTE: u8 = 0xe5;
const ASCII_SPACE: u8 = b' ';
const UTF16_CODE_UNIT_BYTES: usize = 2;

pub(super) fn embedded_font() -> Vec<u8> {
    FontDefinitions::default().font_data["Ubuntu-Light"]
        .font
        .as_ref()
        .as_ref()
        .to_vec()
}

pub(super) fn preferred_family_name(font: &FontRef<'_>) -> Option<String> {
    [StringId::TYPOGRAPHIC_FAMILY_NAME, StringId::FAMILY_NAME]
        .into_iter()
        .find_map(|id| {
            font.localized_strings(id)
                .english_or_first()
                .map(|record| record.to_string().trim().to_owned())
        })
}

pub(super) fn family_names_for_id(font: &FontRef<'_>, id: StringId) -> Vec<String> {
    font.localized_strings(id)
        .map(|record| record.to_string().trim().to_owned())
        .filter(|name| !name.is_empty() && !name.chars().any(char::is_control))
        .collect()
}

pub(super) struct NameRecord {
    pub(super) header_offset: usize,
    pub(super) platform: u16,
    pub(super) name_id: u16,
    pub(super) length: usize,
    pub(super) start: usize,
}

pub(super) fn name_records(font: &FontRef<'_>) -> Vec<NameRecord> {
    let (table_offset, table, count, storage_offset) = name_table_layout(font);
    (0..count)
        .map(|index| {
            let offset = NAME_HEADER_LENGTH + index * NAME_RECORD_LENGTH;
            NameRecord {
                header_offset: table_offset + offset,
                platform: u16::from_be_bytes([table[offset], table[offset + 1]]),
                name_id: name_id(&table, offset),
                length: record_length(&table, offset),
                start: table_offset + storage_offset + string_offset(&table, offset),
            }
        })
        .collect()
}

pub(super) fn with_distinct_family_aliases(mut bytes: Vec<u8>) -> Vec<u8> {
    let records = name_records(&FontRef::new(&bytes).expect("embedded font"));
    let mut localized = false;
    let mut english = false;
    for record in records {
        if !can_mark_family(&record, bytes.len()) {
            continue;
        }
        let unicode = record.platform == PLATFORM_UNICODE && record.length >= UTF16_CODE_UNIT_BYTES;
        if unicode && record.name_id == SUBFAMILY_NAME_ID && !english {
            write_english_alias(&mut bytes, &record);
            english = true;
        } else if unicode && record.name_id == FAMILY_NAME_ID && !localized {
            write_alias(
                &mut bytes,
                &record,
                JAPANESE_LANGUAGE_LOW_BYTE,
                [JAPANESE_DAY_HIGH_BYTE, JAPANESE_DAY_LOW_BYTE],
            );
            localized = true;
        } else {
            mark_family(&mut bytes, &record, unicode);
        }
    }
    bytes
}

fn can_mark_family(record: &NameRecord, size: usize) -> bool {
    matches!(
        record.name_id,
        FAMILY_NAME_ID | TYPOGRAPHIC_FAMILY_NAME_ID | SUBFAMILY_NAME_ID
    ) && record.length > 0
        && record.start + record.length <= size
}

fn write_english_alias(bytes: &mut [u8], record: &NameRecord) {
    bytes[record.header_offset + NAME_ID_HIGH_OFFSET] = UTF16_HIGH_BYTE;
    bytes[record.header_offset + NAME_ID_LOW_OFFSET] = FAMILY_NAME_ID as u8;
    write_alias(
        bytes,
        record,
        ENGLISH_LANGUAGE_LOW_BYTE,
        [UTF16_HIGH_BYTE, b'L'],
    );
}

fn write_alias(bytes: &mut [u8], record: &NameRecord, language: u8, word: [u8; 2]) {
    bytes[record.header_offset + LANGUAGE_HIGH_OFFSET] = LANGUAGE_HIGH_BYTE;
    bytes[record.header_offset + LANGUAGE_LOW_OFFSET] = language;
    let name = &mut bytes[record.start..record.start + record.length];
    name[..UTF16_CODE_UNIT_BYTES].copy_from_slice(&word);
    for chunk in name[UTF16_CODE_UNIT_BYTES..].chunks_exact_mut(UTF16_CODE_UNIT_BYTES) {
        chunk.copy_from_slice(&[UTF16_HIGH_BYTE, ASCII_SPACE]);
    }
}

fn mark_family(bytes: &mut [u8], record: &NameRecord, unicode: bool) {
    let marker = if record.name_id == FAMILY_NAME_ID {
        b'L'
    } else {
        b'T'
    };
    if unicode {
        bytes[record.start] = UTF16_HIGH_BYTE;
        bytes[record.start + 1] = marker;
    } else if record.platform == 1 {
        bytes[record.start] = marker;
    }
}

pub(super) fn name_table_layout(font: &FontRef<'_>) -> (usize, Vec<u8>, usize, usize) {
    let record = font
        .table_directory()
        .table_records()
        .iter()
        .find(|record| record.tag() == skrifa::Tag::new(b"name"))
        .expect("name table");
    let table = font
        .table_data(skrifa::Tag::new(b"name"))
        .expect("name table data")
        .as_bytes()
        .to_owned();
    let count =
        u16::from_be_bytes([table[NAME_COUNT_HIGH_OFFSET], table[NAME_COUNT_LOW_OFFSET]]) as usize;
    let storage_offset = u16::from_be_bytes([
        table[STORAGE_OFFSET_HIGH_OFFSET],
        table[STORAGE_OFFSET_LOW_OFFSET],
    ]) as usize;
    (record.offset() as usize, table, count, storage_offset)
}

fn name_id(table: &[u8], offset: usize) -> u16 {
    u16::from_be_bytes([
        table[offset + NAME_ID_HIGH_OFFSET],
        table[offset + NAME_ID_LOW_OFFSET],
    ])
}

fn record_length(table: &[u8], offset: usize) -> usize {
    u16::from_be_bytes([
        table[offset + LENGTH_HIGH_OFFSET],
        table[offset + LENGTH_LOW_OFFSET],
    ]) as usize
}

fn string_offset(table: &[u8], offset: usize) -> usize {
    u16::from_be_bytes([
        table[offset + STRING_OFFSET_HIGH_OFFSET],
        table[offset + STRING_OFFSET_LOW_OFFSET],
    ]) as usize
}
