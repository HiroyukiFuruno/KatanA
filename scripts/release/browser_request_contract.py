import json
import sys
from pathlib import Path
from browser_frame_contract import verify_frames
from browser_fixture_contract import verify_fixture

request_path, index_path, linked_path, style_path, script_path, image_path = map(Path, sys.argv[1:])
request = json.loads(request_path.read_text())
steps = request.get("steps", [])
if request.get("name") != "v0-22-36-html-headless-preview":
    raise SystemExit("acceptance request must be the v0.22.36 headless preview")
workspace_files = {
    entry.get("name"): entry for entry in request.get("fixture", {}).get("workspace_files", [])
}

for name in ("index.html", "linked-panel.html", "style.css", "actions.js", "resource-image.svg"):
    if name not in workspace_files:
        raise SystemExit(f"acceptance fixture is missing workspace file {name}")

http_server = request.get("fixture", {}).get("http_server", {})
if http_server.get("mount_prefix") != "/app/":
    raise SystemExit("acceptance fixture must mount its workspace at /app/")
if http_server.get("redirects", {}).get("/start") != "/app/index.html":
    raise SystemExit("acceptance fixture must redirect /start to /app/index.html")

actions = [step.get("action") for step in steps if step.get("type") == "action"]
structured_actions = {
    next(iter(action)): action[next(iter(action))]
    for action in actions
    if isinstance(action, dict) and len(action) == 1
}
unit_actions = {action for action in actions if isinstance(action, str)}

rgb_clicks = [
    action["click_rgb_region"]
    for action in actions
    if isinstance(action, dict) and "click_rgb_region" in action
]
if len(rgb_clicks) < 6:
    raise SystemExit("acceptance scenario must click accordion, button, input, prevented link, fragment link, and navigation link")
if any(click.get("search_bounds") is not None for click in rgb_clicks):
    raise SystemExit("HTML acceptance clicks must derive bounds from the rendered browser surface")
for required_action in ("type_text", "resize_window"):
    if required_action not in structured_actions:
        raise SystemExit(f"acceptance scenario is missing {required_action}")
open_url = structured_actions.get("open_fixture_url")
if not isinstance(open_url, dict) or open_url.get("path") != "/start":
    raise SystemExit("acceptance scenario must open the redirecting loopback URL")
typed_text = structured_actions["type_text"].get("text")
if not isinstance(typed_text, str) or not any(ord(character) > 127 for character in typed_text):
    raise SystemExit("acceptance scenario must exercise committed non-ASCII IME text")
if "refresh_document" not in unit_actions:
    raise SystemExit("acceptance scenario is missing refresh_document")
scroll_directions = {
    step.get("direction")
    for step in steps
    if step.get("type") == "scroll" and step.get("pixels", 0) > 0
}
if not {"down", "up"}.issubset(scroll_directions):
    raise SystemExit("acceptance scenario must scroll down and back up through the KRR viewport")

step_types = {step.get("type") for step in steps}
for required_type in (
    "assert_html_browser_viewport_matches_display_rect",
    "assert_html_browser_display_corners_rgb",
    "assert_http_requests",
    "assert_url_history",
):
    if required_type not in step_types:
        raise SystemExit(f"acceptance scenario is missing {required_type}")
corner_assertion = next(
    step for step in steps if step.get("type") == "assert_html_browser_display_corners_rgb"
)
if corner_assertion.get("rgb") != [216, 243, 220]:
    raise SystemExit("acceptance scenario must prove the page-owned color at every HTML viewport corner")
requested_paths = {
    path
    for step in steps
    if step.get("type") == "assert_http_requests"
    for path in step.get("paths", [])
}
required_paths = {
    "/start",
    "/app/index.html",
    "/app/style.css",
    "/app/actions.js",
    "/app/resource-image.svg",
    "/app/linked-panel.html",
}
if not required_paths.issubset(requested_paths):
    raise SystemExit(f"acceptance scenario is missing HTTP request assertions: {sorted(required_paths - requested_paths)}")
history_suffixes = {
    suffix
    for step in steps
    if step.get("type") == "assert_url_history"
    for suffix in step.get("origin_suffixes", [])
}
if not {"/app/index.html", "/app/linked-panel.html#linked-target"}.issubset(history_suffixes):
    raise SystemExit("acceptance scenario must prove both URL documents in tab history")

verify_frames(steps)
verify_fixture(index_path, linked_path, style_path, script_path, image_path)
