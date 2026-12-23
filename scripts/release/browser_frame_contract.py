def verify_frames(steps):
    raw_frame_markers = {
        tuple(step.get("rgb", []))
        for step in steps
        if step.get("type") == "assert_html_browser_frame_contains_rgb"
        and step.get("min_pixels", 0) > 0
    }
    for expected_rgb in ((38, 184, 166), (245, 158, 11)):
        if expected_rgb not in raw_frame_markers:
            raise SystemExit(
                f"acceptance scenario must prove raw KRR pixels for visual resource {expected_rgb}"
            )

    screenshots = {
        step.get("output_name")
        for step in steps
        if step.get("type") == "screenshot"
    }
    required_screenshots = {
        "01-initial-render",
        "01-resource-image",
        "01-embedded-svg",
        "02-accordion-open",
        "03-button-action",
        "04-text-input",
        "05-prevented-navigation",
        "05-scrolled-content",
        "06-fragment-navigation",
        "07-link-navigation",
        "08-reloaded-linked-panel",
        "09-resized-linked-panel",
    }
    missing_screenshots = sorted(required_screenshots - screenshots)
    if missing_screenshots:
        raise SystemExit(f"acceptance scenario is missing screenshots: {missing_screenshots}")

    change_assertions = [
        step for step in steps if step.get("type") == "assert_screenshot_changed"
    ]
    if len(change_assertions) < 7 or any(
        assertion.get("min_changed_pixels", 0) <= 0 for assertion in change_assertions
    ):
        raise SystemExit("acceptance scenario must enforce seven positive screenshot-change assertions")

    expected_rgb_markers = {
        "01-initial-render": [230, 245, 239],
        "01-resource-image": [38, 184, 166],
        "01-embedded-svg": [245, 158, 11],
        "02-accordion-open": [184, 242, 208],
        "03-button-action": [255, 224, 138],
        "04-text-input": [167, 221, 255],
        "05-prevented-navigation": [255, 209, 220],
        "05-scrolled-content": [198, 246, 213],
        "06-fragment-navigation": [214, 245, 227],
        "07-link-navigation": [232, 199, 255],
        "08-reloaded-linked-panel": [232, 199, 255],
        "09-resized-linked-panel": [232, 199, 255],
    }
    rgb_assertions = {
        step.get("screenshot"): step
        for step in steps
        if step.get("type") == "assert_screenshot_contains_rgb"
    }
    for screenshot, expected_rgb in expected_rgb_markers.items():
        assertion = rgb_assertions.get(screenshot)
        if assertion is None:
            raise SystemExit(f"acceptance scenario is missing semantic RGB assertion for {screenshot}")
        if assertion.get("rgb") != expected_rgb or assertion.get("min_pixels", 0) <= 0:
            raise SystemExit(f"acceptance scenario has an invalid semantic RGB assertion for {screenshot}")
    screenshot_positions = {
        step.get("output_name"): position
        for position, step in enumerate(steps)
        if step.get("type") == "screenshot"
    }


    def require_browser_state(
        screenshot: str, expected_origin_suffix: str, expected_rgb: list[int]
    ) -> None:
        position = screenshot_positions[screenshot]
        next_screenshot = min(
            (candidate for candidate in screenshot_positions.values() if candidate > position),
            default=len(steps),
        )
        evidence = steps[position + 1 : next_screenshot]
        if not any(
            step.get("type") == "assert_html_browser_origin"
            and step.get("origin_ends_with") == expected_origin_suffix
            for step in evidence
        ):
            raise SystemExit(
                f"acceptance scenario must prove the complete browser origin after {screenshot}"
            )
        if not any(
            step.get("type") == "assert_html_browser_frame_contains_rgb"
            and step.get("rgb") == expected_rgb
            and step.get("min_pixels", 0) > 0
            for step in evidence
        ):
            raise SystemExit(
                f"acceptance scenario must prove the raw KRR frame after {screenshot}"
            )


    require_browser_state("01-initial-render", "/app/index.html", [38, 184, 166])
    require_browser_state(
        "06-fragment-navigation", "/app/index.html#fragment-target", [214, 245, 227]
    )
    for screenshot in (
        "07-link-navigation",
        "08-reloaded-linked-panel",
        "09-resized-linked-panel",
    ):
        require_browser_state(
            screenshot, "linked-panel.html#linked-target", [232, 199, 255]
        )

    active_document_positions = [
        (position, step.get("path_contains"))
        for position, step in enumerate(steps)
        if step.get("type") == "assert_active_document"
    ]
    fragment_position = screenshot_positions["06-fragment-navigation"]
    navigation_position = screenshot_positions["07-link-navigation"]
    if not any(
        fragment_position < position < navigation_position and path == "Katana://URL"
        for position, path in active_document_positions
    ):
        raise SystemExit("acceptance scenario must keep index.html active after same-document fragment navigation")
    for screenshot in ("07-link-navigation", "08-reloaded-linked-panel", "09-resized-linked-panel"):
        position = screenshot_positions[screenshot]
        next_screenshot = min(
            (candidate for candidate in screenshot_positions.values() if candidate > position),
            default=len(steps),
        )
        if not any(
            position < assertion_position < next_screenshot and path == "Katana://URL"
            for assertion_position, path in active_document_positions
        ):
            raise SystemExit(f"acceptance scenario must keep linked-panel.html active after {screenshot}")
