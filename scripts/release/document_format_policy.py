from __future__ import annotations




TARGET_VERSION = "0.22.41"
CHANGE_NAME = "v0-22-41-document-viewer-defects"
REQUIRED_DEPENDENCIES = {
    "katana-document-viewer": (0, 5, 5),
}
REQUIRED_OFFICE_ENGINE = (0, 6, 10)
REQUIRED_OFFICE_ENGINE_PACKAGE = "office2pdf-katana"
FORBIDDEN_OFFICE_ENGINE_PACKAGE = "office2pdf"
FORBIDDEN_DOCUMENT_MARKERS = (
    "chromium",
    "webview",
    "pdfium",
    "libreoffice",
    "onlyoffice",
    "office2pdf",
    "ironcalc",
    "hayro",
    "calamine",
    "docx_rs",
    "lopdf",
    "quick_xml",
    "zip::",
    "katana_render_runtime",
    "katana_document_viewer_kuc",
    "katana_ui_core",
    "browsersessionadapter",
    "pdfviewersession",
    "officestaticviewersession",
    "spreadsheetviewersession",
    "spreadsheetgridsurface",
    "documentruntime",
    "pagedruntime",
    "spreadsheetruntime",
)
FORBIDDEN_DIRECT_DEPENDENCIES = {
    "calamine",
    "docx-rs",
    "hayro",
    "ironcalc",
    "katana-document-viewer-kuc",
    "katana-ui-core",
    "libreoffice",
    "lopdf",
    "office2pdf",
    "onlyoffice",
    "pdfium-render",
    "quick-xml",
}
FORBIDDEN_KUC_SOURCE_MARKERS = (
    "katana_document_viewer_kuc",
    "katana_ui_core",
)
FORBIDDEN_DOCUMENT_SURFACE_FILES = (
    "grid.rs",
    "grid_cell_text.rs",
    "grid_conditional.rs",
    "grid_paint.rs",
    "page_render.rs",
    "document_runtime.rs",
    "paged_runtime.rs",
    "spreadsheet_runtime.rs",
)
REQUIRED_FORMATS = ("pdf", "docx", "xlsx", "pptx")


def fail(message: str) -> None:
    raise SystemExit(message)
