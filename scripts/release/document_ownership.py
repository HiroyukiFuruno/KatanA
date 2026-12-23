from __future__ import annotations

from pathlib import Path
from document_format_policy import (
    FORBIDDEN_DOCUMENT_MARKERS, FORBIDDEN_DOCUMENT_SURFACE_FILES,
    FORBIDDEN_KUC_SOURCE_MARKERS, fail,
)
from document_markers import reject_markers, require_markers, require_markers_across, source_files


def verify_ownership(root: Path) -> None:
    worker = root / "crates/katana-ui/src/preview_pane/document_surface/worker.rs"
    require_markers(worker, ("DocumentSession::open", "session.apply", "session.frame"))
    require_markers(
        root / "crates/katana-ui/src/preview_pane/document_surface/render.rs",
        ("paint_document_frame",),
    )
    ownership_sources = source_files(
        root, "crates/katana-ui/src/preview_pane/document_surface"
    )
    reject_markers(source_files(root, "crates"), FORBIDDEN_KUC_SOURCE_MARKERS)
    surface_root = root / "crates/katana-ui/src/preview_pane/document_surface"
    for name in FORBIDDEN_DOCUMENT_SURFACE_FILES:
        if (surface_root / name).exists():
            fail(f"KatanA must not own document surface renderer file: {name}")
    ownership_sources.extend(
        root / relative
        for relative in (
            "crates/katana-core/src/document_source.rs",
            "crates/katana-ui/src/app/action/url_source.rs",
            "crates/katana-ui/src/app/url_source/stream.rs",
            "crates/katana-ui/src/app/url_source/types.rs",
        )
    )
    reject_markers(ownership_sources, FORBIDDEN_DOCUMENT_MARKERS)
    require_markers(
        root / "crates/katana-ui/Cargo.toml",
        (
            'name = "kdv-office-worker"',
            'path = "src/bin/kdv-office-worker.rs"',
            'ehttp = { version = "0.7.1", features = ["streaming"] }',
            "[package.metadata.bundle.bin.KatanA]",
            'name = "KatanA Desktop"',
        ),
    )
    require_markers(
        root / "crates/katana-ui/src/bin/kdv-office-worker.rs",
        ("OfficeWorkerEntrypoint::run_from_env",),
    )
    require_markers(
        root / "crates/katana-core/src/update/installer.rs",
        (
            '&extracted_app_path.join("Contents/MacOS")',
            'require_extracted_sidecar(&extract_dir, "kdv-office-worker")',
            'require_extracted_sidecar(&extract_dir, "kdv-office-worker.exe")',
        ),
    )
    update_script_sources = [root / "crates/katana-core/src/update/scripts.rs"]
    update_script_sources.extend(
        source_files(root, "crates/katana-core/src/update/scripts")
    )
    require_markers_across(
        update_script_sources,
        ("TARGET_SIDECAR", "$targetSidecar", "$sidecarBak"),
    )
    require_markers(
        root / "scripts/build/package-mac.sh",
        ("--bin KatanA", "${CONTENTS}/MacOS/kdv-office-worker"),
    )
    for package_script, marker in (
        ("scripts/build/package-linux.sh", "KatanA kdv-office-worker"),
        ("scripts/build/package-windows.sh", "KatanA.exe kdv-office-worker.exe"),
        ("scripts/release/check-release-asset-contract.sh", "kdv-office-worker"),
        ("scripts/release/update-linuxbrew.sh", 'bin.install \\"kdv-office-worker\\"'),
        ("crates/katana-ui/wix/main.wxs", "kdv-office-worker.exe"),
    ):
        require_markers(root / package_script, (marker,))
    require_markers(
        root / "crates/katana-ui/src/app/action/url_source.rs",
        ("ehttp::streaming::fetch", "UrlResponseCollector"),
    )
    require_markers(
        root / "crates/katana-ui/src/preview_pane/document_surface/controls.rs",
        ("horizontal_wrapped", ".stroke("),
    )
    require_markers(
        root / "crates/katana-ui/src/preview_pane/document_surface/render.rs",
        ("queued document command behind in-flight work",),
    )
    require_markers(
        root / "crates/katana-ui/src/preview_pane/document_surface/render_events.rs",
        (
            "received document frame",
            "sending document command",
            "document worker channel was full; preserving command",
        ),
    )
    require_markers(
        root / "crates/katana-ui/src/preview_pane/document_surface/worker.rs",
        ("applying document command", "produced document frame"),
    )
    require_markers(
        root / "crates/katana-ui/src/preview_pane/document_surface/worker_tests.rs",
        (
            "document_surface_preserves_commands_until_each_frame_arrives",
            "document_worker_applies_queued_commands_in_order",
            "document_surface_preserves_a_command_when_the_worker_channel_is_full",
        ),
    )
    require_markers(
        root / "crates/katana-ui/src/app/action/refresh_content.rs",
        ('self.full_refresh_preview(&path, "", is_manual, 1);',),
    )
