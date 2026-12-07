use super::*;

const ZIP_BYTES: &[u8] = &[0x50, 0x4b, 0x03, 0x04, 1];

#[test]
fn detects_each_supported_format_from_matching_metadata_and_signature() {
    let cases = [
        (BinaryDocumentFormat::Pdf, b"%PDF-1.7".as_slice()),
        (BinaryDocumentFormat::Docx, ZIP_BYTES),
        (BinaryDocumentFormat::Xlsx, ZIP_BYTES),
        (BinaryDocumentFormat::Pptx, ZIP_BYTES),
    ];
    for (format, bytes) in cases {
        let path = format!("document.{}", format.extension().to_uppercase());
        assert_eq!(
            Ok(format),
            BinaryDocumentFormat::detect(Path::new(&path), Some(format.mime()), bytes)
        );
        assert_eq!(
            Some(format),
            BinaryDocumentFormat::from_path(Path::new(&path))
        );
    }
}

#[test]
fn accepts_mime_parameters_generic_binary_and_mime_only_sources() {
    assert_eq!(
        Ok(BinaryDocumentFormat::Pdf),
        BinaryDocumentFormat::detect(
            Path::new("download"),
            Some("Application/PDF; charset=binary"),
            b"%PDF-1.7",
        )
    );
    assert_eq!(
        Ok(BinaryDocumentFormat::Docx),
        BinaryDocumentFormat::detect(
            Path::new("document.docx"),
            Some("application/octet-stream"),
            ZIP_BYTES,
        )
    );
    assert_eq!(
        Ok(BinaryDocumentFormat::Xlsx),
        BinaryDocumentFormat::detect(Path::new("sheet.xlsx"), Some(""), ZIP_BYTES)
    );
}

#[test]
fn rejects_unsupported_extension() {
    assert_eq!(
        Err(DocumentSourceError::UnsupportedFormat),
        BinaryDocumentFormat::detect(Path::new("readme.md"), None, b"text")
    );
}

#[test]
fn rejects_unsupported_content_type() {
    assert_eq!(
        Err(DocumentSourceError::UnsupportedContentType(
            "text/html".to_owned()
        )),
        BinaryDocumentFormat::detect(Path::new("document.pdf"), Some("text/html"), b"html")
    );
}

#[test]
fn rejects_conflicting_metadata() {
    assert_eq!(
        Err(DocumentSourceError::MetadataMismatch {
            extension: BinaryDocumentFormat::Pdf,
            mime: BinaryDocumentFormat::Docx,
        }),
        BinaryDocumentFormat::detect(
            Path::new("document.pdf"),
            Some(BinaryDocumentFormat::Docx.mime()),
            ZIP_BYTES,
        )
    );
}

#[test]
fn rejects_malformed_signatures_for_supported_formats() {
    for format in [
        BinaryDocumentFormat::Pdf,
        BinaryDocumentFormat::Docx,
        BinaryDocumentFormat::Xlsx,
        BinaryDocumentFormat::Pptx,
    ] {
        let path = format!("document.{}", format.extension());
        assert_eq!(
            Err(DocumentSourceError::SignatureMismatch(format)),
            BinaryDocumentFormat::detect(Path::new(&path), None, b"invalid")
        );
    }
}

#[test]
fn accepts_all_zip_container_signatures_and_binary_mime_alias() {
    for signature in [ZIP_LOCAL_MAGIC, ZIP_EMPTY_MAGIC, ZIP_SPANNED_MAGIC] {
        assert_eq!(
            Ok(BinaryDocumentFormat::Pptx),
            BinaryDocumentFormat::detect(
                Path::new("slides.pptx"),
                Some("binary/octet-stream"),
                signature,
            )
        );
    }
}
