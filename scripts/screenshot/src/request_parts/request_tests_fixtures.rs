    #[test]
    fn browser_evidence_actions_are_valid_request_steps() {
        let request = serde_json::from_str::<Request>(
            r#"{
                "schema_version": "1",
                "name": "browser-evidence",
                "fixture": {
                    "http_server": {
                        "mount_prefix": "/app/",
                        "redirects": { "/start": "/app/index.html" }
                    }
                },
                "steps": [
                    {
                        "type": "open_file",
                        "file_name": "slides.html",
                        "wait_seconds": 30.0,
                        "wait_for_html_frame": true,
                        "max_first_frame_seconds": 5.0
                    },
                    {
                        "type": "action",
                        "action": {
                            "open_fixture_url": {
                                "path": "/start",
                                "wait_seconds": 0.5
                            }
                        }
                    },
                    {
                        "type": "action",
                        "action": {
                            "open_url": {
                                "url": "file:///tmp/index.html",
                                "timeout_seconds": 30.0
                            }
                        }
                    },
                    {
                        "type": "action",
                        "action": {
                            "click_at": {
                                "x": 120.0,
                                "y": 240.0,
                                "button": "primary",
                                "wait_seconds": 0.5,
                                "wait_for_html_frame": true
                            }
                        }
                    },
                    {
                        "type": "action",
                        "action": {
                            "click_html_viewport_fraction": {
                                "x_fraction": 0.07,
                                "y_fraction": 0.96,
                                "button": "primary",
                                "wait_seconds": 0.5,
                                "wait_for_html_frame": true
                            }
                        }
                    },
                    {
                        "type": "action",
                        "action": {
                            "press_key": {
                                "key": "ArrowRight",
                                "wait_seconds": 0.5,
                                "wait_for_html_frame": true
                            }
                        }
                    },
                    {
                        "type": "action",
                        "action": {
                            "type_text": {
                                "text": "KRR input",
                                "wait_seconds": 0.5
                            }
                        }
                    },
                    {
                        "type": "action",
                        "action": {
                            "click_rgb_region": {
                                "rgb": [31, 95, 139],
                                "min_region_pixels": 100,
                                "search_bounds": {
                                    "x": 400,
                                    "y": 200,
                                    "width": 1200,
                                    "height": 800
                                },
                                "button": "primary",
                                "wait_seconds": 0.5
                            }
                        }
                    },
                    {
                        "type": "action",
                        "action": "refresh_document"
                    },
                    {
                        "type": "action",
                        "action": {
                            "resize_window": {
                                "width": 1100,
                                "height": 700,
                                "wait_seconds": 0.5
                            }
                        }
                    },
                    {
                        "type": "assert_screenshot_changed",
                        "baseline": "before",
                        "current": "after",
                        "min_changed_pixels": 100
                    },
                    {
                      "type": "assert_screenshot_contains_rgb",
                        "screenshot": "after",
                        "rgb": [184, 242, 208],
                        "tolerance": 2,
                      "min_pixels": 100
                    },
                    {
                      "type": "assert_html_browser_viewport_matches_display_rect"
                    },
                    {
                      "type": "assert_html_browser_display_corners_rgb",
                      "rgb": [216, 243, 220],
                      "tolerance": 2
                    },
                    {
                      "type": "assert_http_requests",
                      "paths": ["/start", "/app/index.html"]
                    },
                    {
                      "type": "assert_url_history",
                      "origin_suffixes": ["/app/index.html"]
                    }
                ]
            }"#,
        );

        let request = request.expect("browser evidence request");
        assert!(matches!(
            request.steps.first(),
            Some(Step::OpenFile(step))
                if step.wait_for_html_frame && step.max_first_frame_seconds == Some(5.0)
        ));
        assert!(request.steps.iter().any(|step| matches!(
            step,
            Step::Action(action) if matches!(
                &action.action,
                UiAction::OpenUrl {
                    url,
                    timeout_seconds,
                    expected_error_contains: None,
                }
                    if url == "file:///tmp/index.html" && *timeout_seconds == 30.0
            )
        )));
        assert!(request.steps.iter().any(|step| matches!(
            step,
            Step::Action(action) if matches!(
                action.action,
                UiAction::ClickHtmlViewportFraction {
                    x_fraction: 0.07,
                    y_fraction: 0.96,
                    wait_for_html_frame: true,
                    ..
                }
            )
        )));
        assert!(request.steps.iter().any(|step| matches!(
            step,
            Step::Action(action) if matches!(
                action.action,
                UiAction::PressKey {
                    wait_for_html_frame: true,
                    ..
                }
            )
        )));
    }
