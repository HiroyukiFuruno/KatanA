write_browser_assets() {
    local directory=$1
    cat >"$directory/scripts/screenshot/examples/v0-22-36-html-headless-preview.json" <<'EOF'
{
  "name": "v0-22-36-html-headless-preview",
  "fixture": {
    "http_server": {
      "mount_prefix": "/app/",
      "redirects": {"/start": "/app/index.html"}
    },
    "workspace_files": [
      {"name": "index.html", "source": "index.html"},
      {"name": "linked-panel.html", "source": "linked-panel.html"},
      {"name": "style.css", "source": "style.css"},
      {"name": "actions.js", "source": "actions.js"},
      {"name": "resource-image.svg", "source": "resource-image.svg"}
    ]
  },
  "steps": [
    {"type": "action", "action": {"open_fixture_url": {"path": "/start"}}},
    {"type": "assert_active_document", "path_contains": "Katana://URL"},
    {"type": "screenshot", "output_name": "01-initial-render"},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "01-initial-render", "rgb": [230, 245, 239], "min_pixels": 1},
    {"type": "assert_html_browser_origin", "origin_ends_with": "/app/index.html"},
    {"type": "assert_html_browser_viewport_matches_display_rect"},
    {"type": "assert_html_browser_display_corners_rgb", "rgb": [216, 243, 220]},
    {"type": "assert_http_requests", "paths": ["/start", "/app/index.html", "/app/style.css", "/app/actions.js", "/app/resource-image.svg"]},
    {"type": "assert_url_history", "origin_suffixes": ["/app/index.html"]},
    {"type": "assert_html_browser_frame_contains_rgb", "rgb": [38, 184, 166], "min_pixels": 1},
    {"type": "assert_html_browser_frame_contains_rgb", "rgb": [245, 158, 11], "min_pixels": 1},
    {"type": "screenshot", "output_name": "01-resource-image"},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "01-resource-image", "rgb": [38, 184, 166], "min_pixels": 1},
    {"type": "screenshot", "output_name": "01-embedded-svg"},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "01-embedded-svg", "rgb": [245, 158, 11], "min_pixels": 1},
    {"type": "action", "action": {"click_rgb_region": {}}},
    {"type": "screenshot", "output_name": "02-accordion-open"},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "02-accordion-open", "rgb": [184, 242, 208], "min_pixels": 1},
    {"type": "assert_screenshot_changed", "min_changed_pixels": 1},
    {"type": "action", "action": {"click_rgb_region": {}}},
    {"type": "screenshot", "output_name": "03-button-action"},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "03-button-action", "rgb": [255, 224, 138], "min_pixels": 1},
    {"type": "assert_screenshot_changed", "min_changed_pixels": 1},
    {"type": "action", "action": {"click_rgb_region": {}}},
    {"type": "action", "action": {"type_text": {"text": "日本語 IME入力"}}},
    {"type": "screenshot", "output_name": "04-text-input"},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "04-text-input", "rgb": [167, 221, 255], "min_pixels": 1},
    {"type": "assert_screenshot_changed", "min_changed_pixels": 1},
    {"type": "action", "action": {"click_rgb_region": {}}},
    {"type": "screenshot", "output_name": "05-prevented-navigation"},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "05-prevented-navigation", "rgb": [255, 209, 220], "min_pixels": 1},
    {"type": "assert_screenshot_changed", "min_changed_pixels": 1},
    {"type": "assert_active_document", "path_contains": "Katana://URL"},
    {"type": "scroll", "direction": "down", "pixels": 100, "duration_seconds": 0.1},
    {"type": "screenshot", "output_name": "05-scrolled-content"},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "05-scrolled-content", "rgb": [198, 246, 213], "min_pixels": 1},
    {"type": "assert_screenshot_changed", "min_changed_pixels": 1},
    {"type": "assert_active_document", "path_contains": "Katana://URL"},
    {"type": "scroll", "direction": "up", "pixels": 100, "duration_seconds": 0.1},
    {"type": "action", "action": {"click_rgb_region": {}}},
    {"type": "screenshot", "output_name": "06-fragment-navigation"},
    {"type": "assert_html_browser_origin", "origin_ends_with": "/app/index.html#fragment-target"},
    {"type": "assert_html_browser_frame_contains_rgb", "rgb": [214, 245, 227], "min_pixels": 1},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "06-fragment-navigation", "rgb": [214, 245, 227], "min_pixels": 1},
    {"type": "assert_screenshot_changed", "min_changed_pixels": 1},
    {"type": "assert_active_document", "path_contains": "Katana://URL"},
    {"type": "action", "action": {"click_rgb_region": {}}},
    {"type": "screenshot", "output_name": "07-link-navigation"},
    {"type": "assert_html_browser_origin", "origin_ends_with": "linked-panel.html#linked-target"},
    {"type": "assert_http_requests", "paths": ["/app/linked-panel.html"]},
    {"type": "assert_url_history", "origin_suffixes": ["/app/index.html", "/app/linked-panel.html#linked-target"]},
    {"type": "assert_html_browser_frame_contains_rgb", "rgb": [232, 199, 255], "min_pixels": 1},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "07-link-navigation", "rgb": [232, 199, 255], "min_pixels": 1},
    {"type": "assert_screenshot_changed", "min_changed_pixels": 1},
    {"type": "assert_active_document", "path_contains": "Katana://URL"},
    {"type": "action", "action": "refresh_document"},
    {"type": "screenshot", "output_name": "08-reloaded-linked-panel"},
    {"type": "assert_html_browser_origin", "origin_ends_with": "linked-panel.html#linked-target"},
    {"type": "assert_html_browser_frame_contains_rgb", "rgb": [232, 199, 255], "min_pixels": 1},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "08-reloaded-linked-panel", "rgb": [232, 199, 255], "min_pixels": 1},
    {"type": "assert_active_document", "path_contains": "Katana://URL"},
    {"type": "action", "action": {"resize_window": {}}},
    {"type": "screenshot", "output_name": "09-resized-linked-panel"},
    {"type": "assert_html_browser_origin", "origin_ends_with": "linked-panel.html#linked-target"},
    {"type": "assert_html_browser_frame_contains_rgb", "rgb": [232, 199, 255], "min_pixels": 1},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "09-resized-linked-panel", "rgb": [232, 199, 255], "min_pixels": 1},
    {"type": "assert_active_document", "path_contains": "Katana://URL"}
  ]
}
EOF
    cat >"$directory/scripts/screenshot/examples/v0-22-36-light-image-controls.json" <<'EOF'
{
  "name": "v0-22-36-light-image-controls",
  "fixture": {
    "settings": {
      "theme": "light",
      "preview_show_diagram_controls": true
    },
    "workspace_files": [
      {"name": "light-image-controls.png", "source": "light-image-controls.png"}
    ]
  },
  "steps": [
    {"type": "screenshot", "output_name": "01-light-image-controls"},
    {"type": "assert_screenshot_contains_rgb", "screenshot": "01-light-image-controls", "rgb": [106, 106, 106], "min_pixels": 1000},
    {"type": "action", "action": {"click_node": {"label": "Fullscreen"}}},
    {"type": "screenshot", "output_name": "02-fullscreen-controls"},
    {"type": "action", "action": {"click_node": {"label": "Zoom In"}}},
    {"type": "screenshot", "output_name": "03-fullscreen-zoomed"},
    {"type": "scroll", "direction": "right", "pixels": 100},
    {"type": "screenshot", "output_name": "04-fullscreen-scroll-right"},
    {"type": "scroll", "direction": "down", "pixels": 100},
    {"type": "screenshot", "output_name": "05-fullscreen-scroll-down"},
    {"type": "scroll", "direction": "left", "pixels": 100},
    {"type": "screenshot", "output_name": "06-fullscreen-scroll-left"},
    {"type": "scroll", "direction": "up", "pixels": 100},
    {"type": "screenshot", "output_name": "07-fullscreen-scroll-up"},
    {"type": "assert_screenshot_changed", "baseline": "03-fullscreen-zoomed", "current": "04-fullscreen-scroll-right", "min_changed_pixels": 1},
    {"type": "assert_screenshot_changed", "baseline": "04-fullscreen-scroll-right", "current": "05-fullscreen-scroll-down", "min_changed_pixels": 1},
    {"type": "assert_screenshot_changed", "baseline": "05-fullscreen-scroll-down", "current": "06-fullscreen-scroll-left", "min_changed_pixels": 1},
    {"type": "assert_screenshot_changed", "baseline": "06-fullscreen-scroll-left", "current": "07-fullscreen-scroll-up", "min_changed_pixels": 1}
  ]
}
EOF
    cat >"$directory/scripts/screenshot/fixtures/v0-22-36-html-browser/index.html" <<'EOF'
<link rel="stylesheet" href="style.css"><main id="app-root"><img id="resource-image" src="resource-image.svg">
<svg id="embedded-mermaid-svg"></svg><details></details><a id="prevented-link"></a>
<a id="fragment-link" href="#fragment-target"></a><p id="scroll-target"></p>
<section id="fragment-target"></section>
<div id="action-panel"><button id="action"></button></div><input id="text-input">
<a href="linked-panel.html#linked-target">Open</a><script src="actions.js"></script></main>
EOF
    cat >"$directory/scripts/screenshot/fixtures/v0-22-36-html-browser/style.css" <<'EOF'
:root { --page-edge: #d8f3dc; --space: 12px; }
* { box-sizing: border-box; }
main[data-ready="true"] > .status { background: #e6f5ef !important; }
.visual-assets { display: grid; grid-template-columns: 1fr 1fr; gap: var(--space); }
@media (max-width: 900px) { .visual-assets { grid-template-columns: 1fr; } }
.status { background: #e6f5ef; }
summary { background: #4f9dff; }
input { background: #fff4cc; }
a { background: #b99aff; }
#prevented-link { background: #ffb6c1; }
#scroll-target { background: #c6f6d5; }
#fragment-link { background: #f0a35e; }
#fragment-target { background: #d6f5e3; }
EOF
    cat >"$directory/scripts/screenshot/fixtures/v0-22-36-html-browser/actions.js" <<'EOF'
document.addEventListener('DOMContentLoaded', () => {});
const status = "DOMContentLoaded executed by KRR V8";
const states = ["#b8f2d0", "#ffe08a", "#a7ddff"];
const prevented = "event.preventDefault() #ffd1dc";
const stopped = "event.stopPropagation() Parent click listener must not run";
const fragment = "Same-document fragment requested by KRR V8";
const preserved = "Input state preserved: #d6f5e3";
EOF
    printf '%s\n' '<style>#linked-target { background: #e8c7ff; }</style><section id="linked-target">Linked fragment target loaded by KRR</section>' >"$directory/scripts/screenshot/fixtures/v0-22-36-html-browser/linked-panel.html"
    printf '%s\n' '<svg xmlns="http://www.w3.org/2000/svg" aria-label="External resource pipeline"><rect fill="#26b8a6"/></svg>' >"$directory/scripts/screenshot/fixtures/v0-22-36-html-browser/resource-image.svg"
}
