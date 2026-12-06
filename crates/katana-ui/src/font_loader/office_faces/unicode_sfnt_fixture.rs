use skrifa::FontRef;

use super::sfnt_fixture::name_records;

const FAMILY_NAME_ID: u16 = 1;
const TYPOGRAPHIC_FAMILY_NAME_ID: u16 = 16;
const PLATFORM_UNICODE: u16 = 3;
const UTF16_CODE_UNIT_BYTES: usize = 2;

pub(super) fn with_ecole_family_aliases(mut bytes: Vec<u8>) -> Vec<u8> {
    with_family_aliases(&mut bytes, "École");
    bytes
}

pub(super) fn with_strasse_family_aliases(mut bytes: Vec<u8>) -> Vec<u8> {
    with_family_aliases(&mut bytes, "Straße");
    bytes
}

fn with_family_aliases(bytes: &mut [u8], family_name: &str) {
    let font = FontRef::new(bytes).expect("embedded font");
    for record in name_records(&font) {
        let platform = record.platform;
        let name_id = record.name_id;
        if !matches!(name_id, FAMILY_NAME_ID | TYPOGRAPHIC_FAMILY_NAME_ID)
            || platform != PLATFORM_UNICODE
        {
            continue;
        }
        assert!(
            record.length >= family_name.encode_utf16().count() * UTF16_CODE_UNIT_BYTES,
            "family name record is too short for the Unicode fixture"
        );
        assert!(record.length.is_multiple_of(UTF16_CODE_UNIT_BYTES));
        let mut encoded = family_name.encode_utf16().collect::<Vec<_>>();
        encoded.resize(record.length / UTF16_CODE_UNIT_BYTES, u16::from(b' '));
        for (chunk, code_unit) in bytes[record.start..record.start + record.length]
            .chunks_exact_mut(UTF16_CODE_UNIT_BYTES)
            .zip(encoded)
        {
            chunk.copy_from_slice(&code_unit.to_be_bytes());
        }
    }
}
