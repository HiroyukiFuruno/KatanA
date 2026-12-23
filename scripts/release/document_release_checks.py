from __future__ import annotations

from pathlib import Path
from document_markers import require_markers, require_markers_across


def verify_release_checks(root: Path) -> None:
    require_markers(
        root / "scripts/screenshot/examples/v0-22-38-multi-format-documents.json",
        (
            '"auto_refresh": true',
            '"auto_refresh_interval_secs": 0.25',
            '"expected_document_format": "pdf"',
            '"expected_document_format": "docx"',
            '"expected_document_format": "xlsx"',
            '"expected_document_format": "pptx"',
            '"expected_document_node_kind": "Page"',
            '"source": "target/screenshot-fixtures/representative-with-external-hyperlink.pptx"',
            '"expected_document_node_kind": "Grid"',
            '"open_fixture_document_url"',
            '"open_fixture_document_error_url"',
            '"Document source intake failed"',
            '"authentication or error page"',
            '"Layer: KDV worker"',
            '"encrypted or password protected"',
            '"limit is 268435456 bytes"',
            '"neither HTML nor a supported document"',
            '"Invalid URL: UnsupportedScheme"',
            '"13-pdf-direct-url-recovery"',
        ),
    )
    runner = root / "scripts/screenshot/src/executor_harness.rs"
    checks = ("screenshot_checks.rs", "document_navigation.rs")
    require_markers(runner, tuple(f'mod {Path(name).stem};' for name in checks))
    require_markers_across(
        [runner, *(runner.parent / "executor_harness" / name for name in checks)],
        (
            "DOCUMENT_SCREENSHOT_SETTLE_TIMEOUT_SECONDS",
            "wait_for_document_surface_idle(",
            '"screenshot viewport materialization"',
            '"document navigation"',
            "current={current:?}, idle={idle:?}, failure={failure:?}",
        ),
    )
    require_markers(
        root / ".github/workflows/test-and-build.yml",
        (
            "Run multi-format headless acceptance",
            "v0-22-38-multi-format-documents.json",
            "Upload multi-format headless evidence",
            "multi-format-headless-${{ runner.os }}",
            "mesa-vulkan-drivers",
            "Verify software Vulkan adapter (Linux)",
            'VK_DRIVER_FILES="${lvp_icd}" vulkaninfo --summary',
            "WGPU_BACKEND=vulkan",
        ),
    )
    require_markers(
        root / "scripts/release/preflight.sh",
        (
            'TASK_GATE_MODE=${KATANA_OPENSPEC_TASK_GATE:-strict}',
            '--allow 5.7',
            '--allow 7.5',
            '--allow 8.4',
            'release-artifact-pending',
            'TASK_GATE_ARGS=(--allow 3.3 --allow 4.2 --allow 4.3 --allow 5.1)',
            'TASK_GATE_ARGS=(--allow 5.1)',
            'v0-22-41-document-viewer-defects',
            'check-openspec-task-completion.py',
            'check-document-surface-coverage.py --self-test',
        ),
    )
    require_markers(
        root / "scripts/ci/coverage.sh",
        (
            'cargo build --release --locked -p katana-ui --bin kdv-office-worker',
            'OFFICE_WORKER_SOURCE="$OFFICE_TARGET_DIR/release/$OFFICE_WORKER_NAME"',
            'export KATANA_KDV_OFFICE_WORKER=',
            "cargo llvm-cov report --json | python3 scripts/ci/check-document-surface-coverage.py",
        ),
    )
    require_markers(
        root / "scripts/screenshot/run.sh",
        (
            'BUILD_TARGET_DIR="${REPO_ROOT}/target"',
            'CARGO_TARGET_DIR="${BUILD_TARGET_DIR}" cargo build --release',
            'OFFICE_WORKER="${BUILD_TARGET_DIR}/release/kdv-office-worker"',
            'RUNNER="${BUILD_TARGET_DIR}/release/katana-screenshot"',
            'generate_external_hyperlink_pptx.py',
            'representative-with-external-hyperlink.pptx',
        ),
    )
    require_markers(
        root / "lefthook.yml",
        ("check-pr-ready.sh --pr-bootstrap",),
    )
    require_markers(
        root / ".github/workflows/release-readiness.yml",
        (
            "taiki-e/install-action@67729d5c413db75907f0ad1e39bb04b9c868ff60",
            "tool: cargo-deny@0.20.2",
            'check-pr-ready.sh "$version" --pr-bootstrap',
            "docs/v*-public-release-evidence",
        ),
    )
    require_markers(root / "scripts/release/resolve-readiness-target.sh", ("--post-release-evidence",))
    require_markers(
        root / "scripts/release/check-pr-ready.sh",
        ('source "$(dirname "$0")/resolve-readiness-target.sh"', "Published stable GitHub Release"),
    )
    require_markers(
        root / ".github/workflows/build-and-release.yml",
        (
            "taiki-e/install-action@67729d5c413db75907f0ad1e39bb04b9c868ff60",
            "tool: cargo-deny@0.20.2",
            "cargo install cargo-bundle --version 0.11.0 --locked",
            'check-pr-ready.sh "${{ steps.version.outputs.version_bare }}" --release-artifact-pending',
            "reuse_existing_version:",
            "github.event.inputs.reuse_existing_version != 'true'",
        ),
    )
