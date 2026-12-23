def verify_fixture(index_path, linked_path, style_path, script_path, image_path):
    index = index_path.read_text()
    for marker in (
        'id="app-root"',
        'rel="stylesheet" href="style.css"',
        'id="resource-image" src="resource-image.svg"',
        'id="embedded-mermaid-svg"',
        "<details",
        "id=\"action\"",
        "id=\"text-input\"",
        "linked-panel.html#linked-target",
        "id=\"prevented-link\"",
        "id=\"fragment-link\"",
        "id=\"scroll-target\"",
        "id=\"fragment-target\"",
        '<script src="actions.js"></script>',
    ):
        if marker not in index:
            raise SystemExit(f"acceptance index fixture is missing marker: {marker}")
    style = style_path.read_text()
    for marker in (
        ":root",
        "--page-edge",
        "box-sizing: border-box",
        "grid-template-columns",
        "var(--space)",
        "!important",
        "@media (max-width: 900px)",
        ".status",
        "#e6f5ef",
        "#4f9dff",
        "#fff4cc",
        "#b99aff",
        "#ffb6c1",
        "#c6f6d5",
        "#f0a35e",
    ):
        if marker not in style:
            raise SystemExit(f"acceptance stylesheet fixture is missing marker: {marker}")
    script = script_path.read_text()
    for marker in (
        "document.addEventListener('DOMContentLoaded'",
        "DOMContentLoaded executed by KRR V8",
        "#b8f2d0",
        "#ffe08a",
        "#a7ddff",
        "event.preventDefault()",
        "event.stopPropagation()",
        "Parent click listener must not run",
        "#ffd1dc",
        "Same-document fragment requested by KRR V8",
        "Input state preserved:",
        "#d6f5e3",
    ):
        if marker not in script:
            raise SystemExit(f"acceptance script fixture is missing marker: {marker}")
    linked = linked_path.read_text()
    for marker in ("Linked fragment target loaded by KRR", "#e8c7ff"):
        if marker not in linked:
            raise SystemExit(f"acceptance linked fixture is missing its navigation marker: {marker}")
    image = image_path.read_text()
    for marker in ('xmlns="http://www.w3.org/2000/svg"', '#26b8a6', 'External resource pipeline'):
        if marker not in image:
            raise SystemExit(f"acceptance image fixture is missing marker: {marker}")
