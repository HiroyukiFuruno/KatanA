"""Guard the test job's cache-space mitigation without parsing all YAML."""

from pathlib import Path
import re
import tomllib


def test_job_block(workflow):
    match = re.search(r"(?ms)^  test:\n(.*?)(?=^  [A-Za-z][\w-]*:\n|\Z)", workflow)
    if not match:
        raise AssertionError("could not locate jobs.test block")
    return match.group(1)


def step_block(job, name):
    pattern = rf"(?ms)^      - name: {re.escape(name)}\n(.*?)(?=^      - (?:name|uses):|\Z)"
    match = re.search(pattern, job)
    if not match:
        raise AssertionError(f"could not locate test job step: {name}")
    return match.group(1)


def current_test_job():
    path = Path(__file__).resolve().parents[2] / ".github/workflows/test-and-build.yml"
    return test_job_block(path.read_text(encoding="utf-8"))


class CiBuildContract:
    def test_windows_cross_check_and_native_release_runtime_are_separate(self):
        root = Path(__file__).resolve().parents[2]
        with (root / ".cargo/config.toml").open("rb") as config:
            msvc = tomllib.load(config)["target"]["x86_64-pc-windows-msvc"]
        self.assertIn("target-feature=+crt-static", msvc["rustflags"])
        native = step_block(current_test_job(), "Check Windows tests with static CRT")
        self.assertIn("runner.os == 'Windows' && needs.docs-scope.outputs.skip_product_checks != 'true'", native)
        self.assertIn("host: x86_64-pc-windows-msvc", native)
        self.assertIn('CARGO_ENCODED_RUSTFLAGS=-Ctarget-feature=+crt-static cargo check --locked --workspace --tests', native)
        self.assertNotIn("continue-on-error", native)
        self.assertIn("cargo test --workspace", step_block(current_test_job(), "Run tests"))
        for workflow in ("test-and-build.yml", "build-and-release.yml"):
            source = (root / ".github/workflows" / workflow).read_text(encoding="utf-8")
            self.assertNotIn("target-feature=-crt-static", source)
        for entry in ("platforms/windows/ci/compose.yml", "just/tests.just"):
            source = (root / entry).read_text(encoding="utf-8")
            self.assertIn(
                "CARGO_ENCODED_RUSTFLAGS=-Ctarget-feature=-crt-static "
                "cargo xwin check --locked -q --workspace --target x86_64-pc-windows-msvc --tests",
                source,
            )

    def test_linux_rendering_has_japanese_and_emoji_fonts_in_both_environments(self):
        root = Path(__file__).resolve().parents[2]
        dockerfile = (root / "platforms/linux/ci/Dockerfile").read_text(encoding="utf-8")
        sources = {
            "local": dockerfile.replace("\\\n", " "),
            "ci": step_block(current_test_job(), "Install dependencies (Linux)"),
        }
        for environment, source in sources.items():
            install = re.findall(r"(?m)^\s*(?:RUN |sudo ).*apt-get install ([^\n]+)", source)
            with self.subTest(environment=environment):
                packages = set(" ".join(install).split())
                self.assertIn("fonts-noto-cjk", packages)
                self.assertIn("fonts-noto-color-emoji", packages)

    def test_screenshot_avoids_deprecated_egui_id_constructor(self):
        source_dir = Path(__file__).resolve().parents[2] / "scripts/screenshot/src"
        for source in source_dir.glob("*.rs"):
            with self.subTest(source=source.name):
                self.assertNotRegex(source.read_text(encoding="utf-8"), r"egui::Id::new\s*\(")


    def test_screenshot_and_app_resolve_same_published_dialog(self):
        root = Path(__file__).resolve().parents[2]
        identities = []
        for project in (root, root / "scripts/screenshot"):
            with (project / "Cargo.toml").open("rb") as manifest:
                patches = tomllib.load(manifest)["patch"]["crates-io"]
            self.assertNotIn("egui-file-dialog", patches)
            with (project / "Cargo.lock").open("rb") as lock:
                packages = tomllib.load(lock)["package"]
            matches = [p for p in packages if p["name"] == "egui-file-dialog"]
            self.assertEqual(len(matches), 1)
            package = matches[0]
            self.assertEqual(package["source"], "registry+https://github.com/rust-lang/crates.io-index")
            self.assertRegex(package["checksum"], r"^[a-f0-9]{64}$")
            identities.append((package["version"], package["checksum"]))
            ui, = [p for p in packages if p["name"] == "katana-ui"]
            self.assertIn("egui-file-dialog", ui["dependencies"])
        self.assertEqual(identities[0], identities[1])

    def test_screenshot_and_metrics_use_app_egui_version(self):
        root = Path(__file__).resolve().parents[2]
        with (root / "Cargo.toml").open("rb") as manifest:
            egui_version = tomllib.load(manifest)["workspace"]["dependencies"]["egui"]
        for name in ("screenshot", "paint-metrics"):
            with (root / "scripts" / name / "Cargo.toml").open("rb") as manifest:
                self.assertEqual(tomllib.load(manifest)["dependencies"]["egui"], egui_version)
        with (root / "scripts/screenshot/Cargo.toml").open("rb") as manifest:
            screenshot_kittest = tomllib.load(manifest)["dependencies"]["egui_kittest"]["version"]
        with (root / "crates/katana-ui/Cargo.toml").open("rb") as manifest:
            app_kittest = tomllib.load(manifest)["dev-dependencies"]["egui_kittest"]["version"]
        self.assertEqual(screenshot_kittest, app_kittest)

    def test_patched_cursor_contracts_use_root_lock_and_ui_features(self):
        job = current_test_job()
        cache_tests = step_block(job, "Test patched custom cursor cache")
        command = "cargo test --locked -p katana-ui -p egui-winit --lib cursor_cache::tests"
        self.assertIn(f"run: python3 -B scripts/ci/isolated-test-config.py -- {command}", cache_tests)
        self.assertNotIn("continue-on-error", cache_tests)
        self.assertNotIn("--manifest-path", cache_tests)
        tests_just = (Path(__file__).resolve().parents[2] / "just/tests.just").read_text(
            encoding="utf-8"
        )
        self.assertRegex(tests_just, r"(?m)^test:.*\btest-custom-cursor-cache\b")
        self.assertIn("test-custom-cursor-cache:", tests_just)
        self.assertIn("-p katana-ui -p egui-winit --lib cursor_cache::tests", tests_just)

    def test_patched_backend_contracts_use_root_lock_and_ui_features(self):
        job = current_test_job()
        cache_tests = step_block(job, "Test CommonMark cache contracts")
        command = "cargo test --locked -p katana-ui -p egui_commonmark_backend --lib lazy_highlighting_tests"
        self.assertIn(f"run: python3 -B scripts/ci/isolated-test-config.py -- {command}", cache_tests)
        self.assertNotIn("continue-on-error", cache_tests)
        self.assertNotIn("--manifest-path", cache_tests)
        tests_just = (Path(__file__).resolve().parents[2] / "just/tests.just").read_text(
            encoding="utf-8"
        )
        self.assertRegex(tests_just, r"(?m)^test:.*\btest-commonmark-backend\b")
        self.assertIn("test-commonmark-backend:", tests_just)
        self.assertIn("-p katana-ui -p egui_commonmark_backend --lib lazy_highlighting_tests", tests_just)

    def test_original_failure_sample_is_opt_in_and_cannot_replace_failure(self):
        job = current_test_job()
        tests = step_block(job, "Run tests")
        self.assertIn("KATANA_HTML_FAILURE_SAMPLE: ${{ runner.os == 'macOS' && '1' || '0' }}", tests)
        self.assertNotIn("DEBUG", tests)
        self.assertNotIn("continue-on-error", tests)
        upload = step_block(job, "Upload original HTML failure sample (macOS)")
        self.assertIn("failure()", upload)
        self.assertIn("steps.workspace_tests.outcome == 'failure'", upload)
        self.assertIn("runner.os == 'macOS'", upload)
        self.assertIn("path: target/html-startup-failures", upload)
        self.assertNotIn("cargo test", upload)

    def test_html_failure_trace_preserves_the_original_gate(self):
        job = current_test_job()
        tests = step_block(job, "Run tests")
        self.assertIn("id: workspace_tests", tests)
        self.assertNotIn("continue-on-error", tests)
        self.assertNotIn("DEBUG", tests)
        diagnostic = step_block(job, "Trace failed HTML startup (macOS)")
        self.assertIn("failure()", diagnostic)
        self.assertIn("steps.workspace_tests.outcome == 'failure'", diagnostic)
        self.assertIn("runner.os == 'macOS'", diagnostic)
        self.assertIn("DEBUG: 'true'", diagnostic)
        self.assertIn("scripts/ci/with-office-test-worker.sh", diagnostic)
        self.assertIn("cargo test --locked -p katana-ui --lib", diagnostic)
        self.assertIn(
            "app::action::html_navigation::tests::"
            "file_navigation_to_an_open_dirty_target_preserves_target_state",
            diagnostic,
        )
        self.assertIn("-- --exact --nocapture", diagnostic)
        self.assertNotIn("continue-on-error", diagnostic)
        self.assertLess(job.index("- name: Run tests"), job.index("- name: Trace failed HTML startup (macOS)"))

    def test_test_concurrency_is_bounded_without_skipping_tests(self):
        root = Path(__file__).resolve().parents[2]
        justfile = (root / "Justfile").read_text(encoding="utf-8")
        self.assertIn(
            'export RUST_TEST_THREADS := env_var_or_default("RUST_TEST_THREADS", JOBS)',
            justfile,
        )
        recipes = (root / "just/tests.just").read_text(encoding="utf-8")
        match = re.search(r"(?m)^check-linux:([^\n]*)\n", recipes)
        self.assertIsNotNone(match, "Linux validation recipe must exist")
        prerequisites = match.group(1).split()
        self.assertIn("check-linux-office-worker-contract", prerequisites)
        self.assertIn("check-docker-volume-lifecycle", prerequisites)
        linux = recipes[match.end():].split("\n\n", 1)[0]
        self.assertIn('-e RUST_TEST_THREADS="{{RUST_TEST_THREADS}}"', linux)
        self.assertIn("cargo test --locked -q --workspace", linux)
        self.assertRegex(current_test_job(), r"(?m)^      RUST_TEST_THREADS: 2$")
