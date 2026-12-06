use super::types::{RenderJob, RenderedSection, RendererLogicOps, SectionLifecycle};
use katana_core::markdown::DiagramKind;
use katana_core::preview::PreviewSection;
use std::path::Path;
use std::sync::Arc;

pub(super) struct RenderPlan {
    pub(super) sections: Vec<RenderedSection>,
    pub(super) lifecycle: Vec<SectionLifecycle>,
    pub(super) jobs: Vec<RenderJob>,
    pub(super) active_diagrams: Vec<(DiagramKind, String)>,
}

pub(super) struct RenderPlanBuilder<'a> {
    pub(super) md_file_path: &'a Path,
    pub(super) cache: &'a Arc<dyn katana_platform::CacheFacade>,
    pub(super) force: bool,
    pub(super) generation: u64,
    pub(super) plan: RenderPlan,
}

impl<'a> RenderPlanBuilder<'a> {
    pub(super) fn new(
        resolved_source: &str,
        md_file_path: &'a Path,
        cache: &'a Arc<dyn katana_platform::CacheFacade>,
        force: bool,
        generation: u64,
        section_count: usize,
    ) -> Self {
        Self {
            md_file_path,
            cache,
            force,
            generation,
            plan: RenderPlan {
                sections: Vec::with_capacity(section_count),
                lifecycle: Vec::with_capacity(section_count),
                jobs: Vec::new(),
                active_diagrams: super::core_render_diagram::CoreRenderDiagramOps::active_diagrams(
                    resolved_source,
                ),
            },
        }
    }

    pub(super) fn push_section(&mut self, section: &PreviewSection, ordinal: usize) {
        match section {
            PreviewSection::Markdown(source, lines) => self.push_markdown(source, *lines),
            PreviewSection::Diagram {
                kind,
                source,
                lines,
            } => self.push_diagram(kind, source, *lines, ordinal),
            PreviewSection::LocalImage { path, alt, lines } => {
                self.push_local_image(path, alt, *lines, ordinal)
            }
        }
    }

    fn push_markdown(&mut self, source: &str, lines: usize) {
        let processed =
            katana_core::preview::types::MathPreviewOps::process_relaxed_math(source).to_string();
        self.plan
            .sections
            .push(RenderedSection::Markdown(processed, lines));
        self.plan.lifecycle.push(SectionLifecycle {
            is_loaded: true,
            is_drawn: false,
        });
    }

    fn push_diagram(&mut self, kind: &DiagramKind, source: &str, lines: usize, ordinal: usize) {
        Self::push_active_diagram(&mut self.plan.active_diagrams, kind, source);
        if !self.force && self.push_cached_diagram(kind, source, lines) {
            return;
        }
        self.push_pending_diagram(kind, source, lines, ordinal, &format!("{kind:?}"));
    }

    pub(super) fn push_pending_diagram(
        &mut self,
        kind: &DiagramKind,
        source: &str,
        lines: usize,
        ordinal: usize,
        pending_kind: &str,
    ) {
        self.plan.sections.push(RenderedSection::Pending {
            kind: pending_kind.to_owned(),
            source: source.to_owned(),
            source_lines: lines,
        });
        self.plan.jobs.push(RenderJob {
            kind: kind.clone(),
            src: source.to_owned(),
            cache: self.cache.clone(),
            document_path: self.md_file_path.to_path_buf(),
            source_lines: lines,
            generation: self.generation,
            ordinal,
            force: self.force,
        });
        self.plan.lifecycle.push(SectionLifecycle {
            is_loaded: false,
            is_drawn: false,
        });
    }

    pub(super) fn push_cached_diagram(
        &mut self,
        kind: &DiagramKind,
        source: &str,
        lines: usize,
    ) -> bool {
        let Some(result) = super::diagram_cache::DiagramRenderCacheCoordinator::cached_result(
            self.cache,
            self.md_file_path,
            kind,
            source,
        ) else {
            return false;
        };
        self.plan
            .sections
            .push(RendererLogicOps::map_diagram_result(
                kind, source, result, lines,
            ));
        self.plan.lifecycle.push(SectionLifecycle {
            is_loaded: true,
            is_drawn: false,
        });
        true
    }

    fn push_active_diagram(
        active_diagrams: &mut Vec<(DiagramKind, String)>,
        kind: &DiagramKind,
        source: &str,
    ) {
        if active_diagrams
            .iter()
            .any(|(active_kind, active_source)| active_kind == kind && active_source == source)
        {
            return;
        }
        active_diagrams.push((kind.clone(), source.to_owned()));
    }

    pub(super) fn finish(self) -> RenderPlan {
        self.plan
    }
}
