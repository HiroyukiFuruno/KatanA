missing_fragment_dir="$TMP_ROOT/missing-fragment"
write_fixture "$missing_fragment_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_fragment_dir/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
request["steps"] = [
    step
    for step in request["steps"]
    if step.get("output_name") != "06-fragment-navigation"
    and step.get("screenshot") != "06-fragment-navigation"
]
path.write_text(json.dumps(request))
PY
expect_reject "missing same-document fragment evidence" "$missing_fragment_dir"

missing_origin_dir="$TMP_ROOT/missing-origin"
write_fixture "$missing_origin_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_origin_dir/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
request["steps"] = [
    step
    for step in request["steps"]
    if step.get("type") != "assert_html_browser_origin"
]
path.write_text(json.dumps(request))
PY
expect_reject "missing complete browser origin evidence" "$missing_origin_dir"

missing_raw_frame_dir="$TMP_ROOT/missing-raw-frame"
write_fixture "$missing_raw_frame_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_raw_frame_dir/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
request["steps"] = [
    step
    for step in request["steps"]
    if step.get("type") != "assert_html_browser_frame_contains_rgb"
]
path.write_text(json.dumps(request))
PY
expect_reject "missing raw KRR frame evidence" "$missing_raw_frame_dir"

ascii_only_input_dir="$TMP_ROOT/ascii-only-input"
write_fixture "$ascii_only_input_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$ascii_only_input_dir/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
for step in request["steps"]:
    action = step.get("action")
    if isinstance(action, dict) and "type_text" in action:
        action["type_text"]["text"] = "ASCII only"
path.write_text(json.dumps(request))
PY
expect_reject "missing committed non-ASCII IME input" "$ascii_only_input_dir"

fixed_click_bounds_dir="$TMP_ROOT/fixed-click-bounds"
write_fixture "$fixed_click_bounds_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$fixed_click_bounds_dir/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
for step in request["steps"]:
    action = step.get("action")
    if isinstance(action, dict) and "click_rgb_region" in action:
        action["click_rgb_region"]["search_bounds"] = {
            "x": 500,
            "y": 250,
            "width": 2000,
            "height": 1000,
        }
        break
path.write_text(json.dumps(request))
PY
expect_reject "fixed HTML click search bounds" "$fixed_click_bounds_dir"

native_request_name_dir="$TMP_ROOT/native-request-name"
write_fixture "$native_request_name_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$native_request_name_dir/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
request = json.loads(path.read_text())
request["name"] = "v0-22-36-html-native-window-preview"
path.write_text(json.dumps(request))
PY
expect_reject "native-window acceptance request name" "$native_request_name_dir"

native_runner_dir="$TMP_ROOT/native-runner"
write_fixture "$native_runner_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
printf '%s\n' 'mod executor_native; // --native-window' >"$native_runner_dir/scripts/screenshot/src/main.rs"
expect_reject "native-window acceptance runner" "$native_runner_dir"

expect_reject "withdrawn v0.29.0 target" "$pass_dir" 0.29.0
