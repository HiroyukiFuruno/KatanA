use std::collections::BTreeMap;

pub(super) const SFNT_TAG_BYTES: usize = 4;
const SFNT_TABLE_COUNT_OFFSET: usize = 4;
const SFNT_TABLE_COUNT_BYTES: usize = 2;
const SFNT_TABLE_DIRECTORY_OFFSET: usize = 12;
const SFNT_TABLE_RECORD_BYTES: usize = 16;
const SFNT_TABLE_OFFSET_FIELD: usize = 8;
const SFNT_TABLE_LENGTH_FIELD: usize = 12;
const TTC_OFFSET_TABLE_OFFSET: usize = 12;
const TTC_OFFSET_BYTES: usize = 4;
const TTC_FACE_COUNT_OFFSET: usize = 8;
const HEAD_CHECKSUM_OFFSET: usize = 8;
const HEAD_CHECKSUM_END: usize = 12;

pub(super) fn assert_tables(source: &[u8], source_index: u32, extracted: &[u8]) {
    let source_tables = sfnt_tables(source, sfnt_offsets(source)[source_index as usize]);
    let extracted_tables = sfnt_tables(extracted, 0);
    assert_eq!(source_tables.len(), extracted_tables.len());
    for (tag, mut expected) in source_tables {
        let actual = extracted_tables.get(&tag).expect("selected table retained");
        if &tag == b"head" {
            expected[HEAD_CHECKSUM_OFFSET..HEAD_CHECKSUM_END].fill(0);
        }
        let mut actual = actual.clone();
        if &tag == b"head" {
            actual[HEAD_CHECKSUM_OFFSET..HEAD_CHECKSUM_END].fill(0);
        }
        assert_eq!(actual, expected, "table {:?} changed", tag);
    }
}

fn sfnt_offsets(bytes: &[u8]) -> Vec<usize> {
    let count = u32::from_be_bytes(
        bytes[TTC_FACE_COUNT_OFFSET..HEAD_CHECKSUM_END]
            .try_into()
            .expect("TTC count is four bytes"),
    );
    (0..count)
        .map(|index| {
            let offset = TTC_OFFSET_TABLE_OFFSET + index as usize * TTC_OFFSET_BYTES;
            u32::from_be_bytes(
                bytes[offset..offset + TTC_OFFSET_BYTES]
                    .try_into()
                    .expect("TTC offset is four bytes"),
            ) as usize
        })
        .collect()
}

fn sfnt_tables(bytes: &[u8], base: usize) -> BTreeMap<[u8; SFNT_TAG_BYTES], Vec<u8>> {
    let count = u16::from_be_bytes(
        bytes[base + SFNT_TABLE_COUNT_OFFSET
            ..base + SFNT_TABLE_COUNT_OFFSET + SFNT_TABLE_COUNT_BYTES]
            .try_into()
            .expect("table count is two bytes"),
    );
    (0..count)
        .map(|index| {
            let entry =
                base + SFNT_TABLE_DIRECTORY_OFFSET + index as usize * SFNT_TABLE_RECORD_BYTES;
            let tag = bytes[entry..entry + SFNT_TAG_BYTES]
                .try_into()
                .expect("table tag is four bytes");
            let offset = u32::from_be_bytes(
                bytes[entry + SFNT_TABLE_OFFSET_FIELD..entry + SFNT_TABLE_LENGTH_FIELD]
                    .try_into()
                    .expect("table offset is four bytes"),
            ) as usize;
            let length = u32::from_be_bytes(
                bytes[entry + SFNT_TABLE_LENGTH_FIELD..entry + SFNT_TABLE_RECORD_BYTES]
                    .try_into()
                    .expect("table length is four bytes"),
            ) as usize;
            (tag, bytes[offset..offset + length].to_vec())
        })
        .collect()
}
