pub mod fence;
pub mod html;
pub mod local_image;
pub mod math;

use crate::markdown::DiagramBlock;
use crate::preview::types::{PreviewSection, PreviewSectionOps};
use crate::preview::{DiagramSectionOps, HtmlPreviewOps};

impl PreviewSectionOps {
    pub fn split_sections(content: &str) -> Vec<PreviewSection> {
        let (clean_content, footnotes) = Self::remove_footnotes(content);
        let mut sections = Self::split_diagram_sections(&clean_content);
        Self::append_footnotes(&mut sections, &footnotes);
        sections
    }

    fn remove_footnotes(content: &str) -> (String, String) {
        let footnote_spans = Self::footnote_spans(content);
        let mut clean_content = String::with_capacity(content.len());
        let mut footnotes = String::new();
        let mut last_end = 0;

        for span in footnote_spans {
            if span.start >= last_end {
                clean_content.push_str(&content[last_end..span.start]);
                let footnote_text = &content[span.start..span.end];
                footnotes.push_str(footnote_text);
                footnotes.push('\n');

                /* WHY: Preserve newlines so global_line_offset remains accurate. */
                let newlines_count = footnote_text.chars().filter(|c| *c == '\n').count();
                clean_content.extend(std::iter::repeat_n('\n', newlines_count));
                last_end = span.end;
            }
        }
        clean_content.push_str(&content[last_end..]);
        (clean_content, footnotes)
    }

    fn footnote_spans(content: &str) -> Vec<std::ops::Range<usize>> {
        /* WHY: Extract definitions globally before parsing diagram block boundaries. */
        let mut opts = pulldown_cmark::Options::empty();
        opts.insert(pulldown_cmark::Options::ENABLE_FOOTNOTES);
        let parser = pulldown_cmark::Parser::new_ext(content, opts).into_offset_iter();
        let mut spans = Vec::new();
        for (event, span) in parser {
            if let pulldown_cmark::Event::Start(pulldown_cmark::Tag::FootnoteDefinition(_)) = event
            {
                spans.push(span);
            }
        }
        spans.sort_by_key(|span| span.start);
        spans
    }

    fn split_diagram_sections(clean_content: &str) -> Vec<PreviewSection> {
        let mut sections = Vec::new();
        let mut remaining = clean_content;
        let mut acc = String::new();

        while !remaining.is_empty() {
            let Some((pos, marker)) = Self::find_marker(remaining) else {
                acc.push_str(remaining);
                break;
            };
            remaining = Self::consume_marker(remaining, pos, marker, &mut acc, &mut sections);
        }

        Self::push_pending_markdown(&mut acc, &mut sections);

        sections
    }

    fn find_marker(remaining: &str) -> Option<(usize, &str)> {
        let markers = ["```", "~~~", "<mxGraphModel", "@startuml"];
        markers
            .into_iter()
            .filter_map(|marker| {
                let position = if remaining.starts_with(marker) {
                    Some(0)
                } else {
                    /* WHY: Fences must start at the beginning of a line. */
                    remaining.find(&format!("\n{marker}")).map(|p| p + 1)
                }?;
                Some((position, marker))
            })
            .min_by_key(|(position, _)| *position)
    }

    fn consume_marker<'a>(
        remaining: &'a str,
        pos: usize,
        marker: &str,
        acc: &mut String,
        sections: &mut Vec<PreviewSection>,
    ) -> &'a str {
        let content_from_marker = &remaining[pos..];
        let Some((kind, source, after)) =
            DiagramSectionOps::try_parse_diagram_fence(content_from_marker)
        else {
            /* WHY: Skip non-diagram fence bodies to avoid extracting nested diagrams. */
            let consume_len =
                DiagramSectionOps::non_diagram_fence_consume_len(pos, marker, remaining);
            acc.push_str(&remaining[..consume_len]);
            return &remaining[consume_len..];
        };

        acc.push_str(&remaining[..pos]);
        Self::push_pending_markdown(acc, sections);

        let consumed_len = content_from_marker.len() - after.len();
        sections.push(PreviewSection::Diagram {
            kind,
            source,
            lines: Self::count_lines(&content_from_marker[..consumed_len]),
        });
        after
    }

    fn push_pending_markdown(acc: &mut String, sections: &mut Vec<PreviewSection>) {
        if !acc.is_empty() {
            sections.push(PreviewSection::Markdown(
                acc.clone(),
                Self::count_lines(acc),
            ));
            acc.clear();
        }
    }

    fn append_footnotes(sections: &mut Vec<PreviewSection>, footnotes: &str) {
        /* WHY: Append global footnotes to Markdown sections without changing line counts. */
        if !footnotes.is_empty() {
            let mut has_markdown = false;
            for section in sections.iter_mut() {
                if let PreviewSection::Markdown(md, _) = section {
                    md.push_str("\n\n");
                    md.push_str(footnotes);
                    has_markdown = true;
                }
            }
            if !has_markdown {
                sections.push(PreviewSection::Markdown(format!("\n\n{}", footnotes), 0));
            }
        }
    }

    pub fn split_into_sections(content: &str) -> Vec<PreviewSection> {
        let initial = Self::split_sections(content);
        crate::preview::ImageSectionOps::extract_standalone_images(initial)
    }

    pub fn render_sections(secs: Vec<PreviewSection>, base_dir: &std::path::Path) -> String {
        let mut html = String::new();
        for sec in secs {
            match sec {
                PreviewSection::Markdown(md, _) => {
                    html.push_str(&HtmlPreviewOps::parse_html(&md, base_dir));
                }
                PreviewSection::Diagram { kind, source, .. } => {
                    let block = DiagramBlock { kind, source };
                    html.push_str(&block.render().to_html());
                }
                PreviewSection::LocalImage { path, alt, .. } => {
                    html.push_str(&format!(r#"<img src="{path}" alt="{alt}">"#));
                }
            }
        }
        html
    }
}

impl PreviewSectionOps {
    fn count_lines(s: &str) -> usize {
        s.chars().filter(|c| *c == '\n').count() + usize::from(!s.is_empty() && !s.ends_with('\n'))
    }
}
