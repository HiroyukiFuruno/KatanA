use katana_core::markdown::DiagramKind;

pub(super) struct CoreRenderDiagramOps;

impl CoreRenderDiagramOps {
    pub(super) fn active_diagrams(source: &str) -> Vec<(DiagramKind, String)> {
        katana_core::preview::DiagramAstBlockExtractor::extract(source)
            .into_iter()
            .map(|block| (block.kind, block.source))
            .collect()
    }
}
