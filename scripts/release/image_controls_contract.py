import json
import sys
from pathlib import Path

request = json.loads(Path(sys.argv[1]).read_text())
if request.get("name") != "v0-22-36-light-image-controls":
    raise SystemExit("image controls request must target v0.22.36")

settings = request.get("fixture", {}).get("settings", {})
if settings.get("theme") != "light" or settings.get("preview_show_diagram_controls") is not True:
    raise SystemExit("image controls evidence must use the light theme with controls enabled")
workspace_files = request.get("fixture", {}).get("workspace_files", [])
if not any(entry.get("name") == "light-image-controls.png" for entry in workspace_files):
    raise SystemExit("image controls evidence must load the white-background image fixture")

steps = request.get("steps", [])
node_clicks = {
    step.get("action", {}).get("click_node", {}).get("label")
    for step in steps
    if isinstance(step.get("action"), dict)
}
if not {"Fullscreen", "Zoom In"}.issubset(node_clicks):
    raise SystemExit("image controls evidence must enter fullscreen and zoom the image")

directions = {
    step.get("direction")
    for step in steps
    if step.get("type") == "scroll" and step.get("pixels", 0) > 0
}
if directions != {"right", "down", "left", "up"}:
    raise SystemExit("image controls evidence must scroll right, down, left, and up")

screenshots = {
    step.get("output_name")
    for step in steps
    if step.get("type") == "screenshot"
}
required_screenshots = {
    "01-light-image-controls",
    "02-fullscreen-controls",
    "03-fullscreen-zoomed",
    "04-fullscreen-scroll-right",
    "05-fullscreen-scroll-down",
    "06-fullscreen-scroll-left",
    "07-fullscreen-scroll-up",
}
if missing := sorted(required_screenshots - screenshots):
    raise SystemExit(f"image controls evidence is missing screenshots: {missing}")

expected_changes = {
    ("03-fullscreen-zoomed", "04-fullscreen-scroll-right"),
    ("04-fullscreen-scroll-right", "05-fullscreen-scroll-down"),
    ("05-fullscreen-scroll-down", "06-fullscreen-scroll-left"),
    ("06-fullscreen-scroll-left", "07-fullscreen-scroll-up"),
}
actual_changes = {
    (step.get("baseline"), step.get("current"))
    for step in steps
    if step.get("type") == "assert_screenshot_changed"
    and step.get("min_changed_pixels", 0) > 0
}
if not expected_changes.issubset(actual_changes):
    raise SystemExit("image controls evidence must assert a rendered change after every pan")

if not any(
    step.get("type") == "assert_screenshot_contains_rgb"
    and step.get("screenshot") == "01-light-image-controls"
    and step.get("rgb") == [106, 106, 106]
    and step.get("min_pixels", 0) >= 1000
    for step in steps
):
    raise SystemExit("image controls evidence must prove the fixed control background on white")
