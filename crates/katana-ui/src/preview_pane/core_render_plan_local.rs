use super::core_render_plan::RenderPlanBuilder;
use super::types::{RenderedSection, SectionLifecycle};
use katana_core::markdown::DiagramKind;
use std::path::{Path, PathBuf};

impl<'a> RenderPlanBuilder<'a> {
    pub(super) fn push_local_image(&mut self, path: &str, alt: &str, lines: usize, ordinal: usize) {
        let path_buf = PathBuf::from(path.trim_start_matches("file://"));
        if path_buf.extension().and_then(|s| s.to_str()) != Some("drawio") {
            return self.push_normal_image(&path_buf, alt, lines);
        }
        let Ok(xml) = std::fs::read_to_string(&path_buf) else {
            return self.push_normal_image(&path_buf, alt, lines);
        };
        self.plan
            .active_diagrams
            .push((DiagramKind::DrawIo, xml.clone()));
        if !self.force && self.push_cached_diagram(&DiagramKind::DrawIo, &xml, lines) {
            return;
        }
        self.push_pending_diagram(&DiagramKind::DrawIo, &xml, lines, ordinal, "Drawio");
    }

    fn push_normal_image(&mut self, path: &Path, alt: &str, lines: usize) {
        self.plan.sections.push(RenderedSection::LocalImage {
            path: path.to_path_buf(),
            alt: alt.to_owned(),
            source_lines: lines,
        });
        self.plan.lifecycle.push(SectionLifecycle {
            is_loaded: true,
            is_drawn: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview_pane::types::RenderedSection;
    use std::sync::Arc;

    const TEST_GENERATION: u64 = 17;
    const TEST_SOURCE_LINES: usize = 23;

    #[test]
    fn local_drawio_pending_preserves_legacy_kind_source_and_generation() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("diagram.drawio");
        let source = "<mxGraphModel><root/></mxGraphModel>";
        std::fs::write(&path, source).unwrap();
        let path = path.to_string_lossy().into_owned();
        let cache: Arc<dyn katana_platform::CacheFacade> =
            Arc::new(katana_platform::InMemoryCacheService::default());
        let mut builder = RenderPlanBuilder::new(
            "",
            Path::new("/tmp/local-drawio.md"),
            &cache,
            false,
            TEST_GENERATION,
            1,
        );

        builder.push_local_image(&path, "diagram", TEST_SOURCE_LINES, 4);
        let plan = builder.finish();

        assert!(matches!(
            &plan.sections[0],
            RenderedSection::Pending { kind, source: actual, source_lines }
                if kind == "Drawio" && actual == source && *source_lines == TEST_SOURCE_LINES
        ));
        assert_eq!(plan.jobs.len(), 1);
        assert_eq!(plan.jobs[0].kind, DiagramKind::DrawIo);
        assert_eq!(plan.jobs[0].src, source);
        assert_eq!(plan.jobs[0].generation, TEST_GENERATION);
        assert_eq!(plan.jobs[0].ordinal, 4);
    }

    #[test]
    fn local_drawio_cache_hit_skips_pending_job() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("cached.drawio");
        let source = "<mxGraphModel><root/></mxGraphModel>";
        std::fs::write(&path, source).unwrap();
        let cache: Arc<dyn katana_platform::CacheFacade> = Arc::new(
            katana_platform::DefaultCacheService::new(temp.path().join("cache.json")),
        );
        let document = temp.path().join("document.md");
        crate::preview_pane::diagram_cache::DiagramRenderCacheCoordinator::store_svg(
            &cache,
            &document,
            &DiagramKind::DrawIo,
            source,
            "<svg width=\"10\" height=\"10\"><rect width=\"10\" height=\"10\"/></svg>",
        );
        let mut builder = RenderPlanBuilder::new("", &document, &cache, false, 3, 1);

        builder.push_local_image(path.to_str().unwrap(), "cached", 8, 0);
        let plan = builder.finish();

        assert!(plan.jobs.is_empty());
        assert!(plan.lifecycle[0].is_loaded);
        assert!(!matches!(plan.sections[0], RenderedSection::Pending { .. }));
    }

    #[test]
    fn local_drawio_read_failure_falls_back_to_local_image() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("missing.drawio");
        let cache: Arc<dyn katana_platform::CacheFacade> =
            Arc::new(katana_platform::InMemoryCacheService::default());
        let mut builder =
            RenderPlanBuilder::new("", Path::new("/tmp/missing-drawio.md"), &cache, false, 5, 1);

        builder.push_local_image(path.to_str().unwrap(), "missing", 11, 0);
        let plan = builder.finish();

        assert!(matches!(
            &plan.sections[0],
            RenderedSection::LocalImage { path: actual, alt, source_lines }
                if actual == &path && alt == "missing" && *source_lines == 11
        ));
        assert!(plan.jobs.is_empty());
    }
}
