missing_interaction_dir="$TMP_ROOT/missing-interaction"
write_fixture "$missing_interaction_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
mv \
    "$missing_interaction_dir/scripts/screenshot/fixtures/v0-22-36-html-browser/index.html" \
    "$missing_interaction_dir/scripts/screenshot/fixtures/v0-22-36-html-browser/index.html.missing"
expect_reject "missing interactive acceptance fixture" "$missing_interaction_dir"

missing_resource_dir="$TMP_ROOT/missing-resource"
write_fixture "$missing_resource_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
mv \
    "$missing_resource_dir/scripts/screenshot/fixtures/v0-22-36-html-browser/resource-image.svg" \
    "$missing_resource_dir/scripts/screenshot/fixtures/v0-22-36-html-browser/resource-image.svg.missing"
expect_reject "missing external image acceptance fixture" "$missing_resource_dir"

missing_semantic_dir="$TMP_ROOT/missing-semantic"
write_fixture "$missing_semantic_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_semantic_dir/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
request["steps"] = [
    step
    for step in request["steps"]
    if not (
        step.get("type") == "assert_screenshot_contains_rgb"
        and step.get("screenshot") == "03-button-action"
    )
]
path.write_text(json.dumps(request))
PY
expect_reject "missing semantic action-state assertion" "$missing_semantic_dir"

missing_loopback_open_dir="$TMP_ROOT/missing-loopback-open-url"
write_fixture "$missing_loopback_open_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_loopback_open_dir/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
request["steps"] = [
    step
    for step in request["steps"]
    if not (
        isinstance(step.get("action"), dict)
        and "open_fixture_url" in step["action"]
    )
]
path.write_text(json.dumps(request))
PY
expect_reject "missing loopback open_fixture_url action" "$missing_loopback_open_dir"

missing_http_requests_assert_dir="$TMP_ROOT/missing-http-requests-assert"
write_fixture "$missing_http_requests_assert_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_http_requests_assert_dir/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
request["steps"] = [
    step for step in request["steps"] if step.get("type") != "assert_http_requests"
]
path.write_text(json.dumps(request))
PY
expect_reject "missing assert_http_requests step" "$missing_http_requests_assert_dir"

missing_stop_propagation_dir="$TMP_ROOT/missing-stop-propagation"
write_fixture "$missing_stop_propagation_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_stop_propagation_dir/scripts/screenshot/fixtures/v0-22-36-html-browser/actions.js" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1])
lines = path.read_text().splitlines(keepends=True)
path.write_text("".join(line for line in lines if "event.stopPropagation()" not in line))
PY
expect_reject "missing fixture event.stopPropagation" "$missing_stop_propagation_dir"

missing_advanced_css_dir="$TMP_ROOT/missing-advanced-css-marker"
write_fixture "$missing_advanced_css_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_advanced_css_dir/scripts/screenshot/fixtures/v0-22-36-html-browser/style.css" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1])
lines = path.read_text().splitlines(keepends=True)
path.write_text("".join(line for line in lines if "grid-template-columns" not in line))
PY
expect_reject "missing advanced CSS marker" "$missing_advanced_css_dir"

missing_lifecycle_dir="$TMP_ROOT/missing-lifecycle"
write_fixture "$missing_lifecycle_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_lifecycle_dir/scripts/screenshot/fixtures/v0-22-36-html-browser/actions.js" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1])
path.write_text(
    path.read_text().replace("document.addEventListener('DOMContentLoaded', () => {});\n", "")
)
PY
expect_reject "missing DOMContentLoaded lifecycle initialization" "$missing_lifecycle_dir"

missing_horizontal_pan_dir="$TMP_ROOT/missing-horizontal-pan"
write_fixture "$missing_horizontal_pan_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_horizontal_pan_dir/scripts/screenshot/examples/v0-22-36-light-image-controls.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
request["steps"] = [
    step
    for step in request["steps"]
    if step.get("direction") not in {"right", "left"}
    and "scroll-right" not in step.get("output_name", "")
    and "scroll-left" not in step.get("output_name", "")
    and "scroll-right" not in step.get("baseline", "")
    and "scroll-right" not in step.get("current", "")
    and "scroll-left" not in step.get("baseline", "")
    and "scroll-left" not in step.get("current", "")
]
path.write_text(json.dumps(request))
PY
expect_reject "missing horizontal fullscreen pan evidence" "$missing_horizontal_pan_dir"
