use comrak::nodes::NodeValue;
use comrak::{Arena, Options, parse_document};

#[test]
fn test_sourcepos_bytes() {
    let arena = Arena::new();
    let src = "Hello\nThis is an ![alt](test.png) text\n";
    let doc = parse_document(&arena, src, &Options::default());
    for node in doc.descendants() {
        if let NodeValue::Image(_) = node.data.borrow().value {
            let pos = node.data.borrow().sourcepos;
            let lines: Vec<&str> = src.lines().collect();
            let line = lines[pos.start.line - 1];
            let extracted = &line[pos.start.column - 1..pos.end.column];
            assert_eq!(extracted, "![alt](test.png)");
        }
    }
}
