    use super::{Request, ScrollDirection, Step, UiAction};

    #[test]
    fn close_all_documents_preserves_the_shared_deadline() {
        let action: UiAction =
            serde_json::from_str(r#"{"close_all_documents":{"wait_seconds":5.0}}"#)
                .expect("close-all action must deserialize");
        assert_eq!(action, UiAction::CloseAllDocuments { wait_seconds: 5.0 });
    }

    #[test]
    fn typography_fixture_requires_heading_measurements_and_explicit_font_size() {
        let request: Request =
            serde_json::from_str(include_str!("../../examples/sample-typography.json"))
                .expect("valid typography fixture");
        assert_eq!(request.fixture.settings.font_size, Some(14.0));
        assert!(request.steps.iter().any(|step| matches!(step,
            Step::RecordTypography(record) if record.required_text == ["H1 Heading", "H2 Heading", "H3 Heading", "H4 Heading"]
        )));
    }

    #[test]
    fn launch_rejects_ambiguous_logical_and_physical_viewports() {
        let request: Request = serde_json::from_str(
            r#"{
                "schema_version": "1",
                "name": "ambiguous-launch",
                "steps": [{
                    "type": "launch",
                    "viewport": { "width": 1280, "height": 900 },
                    "logical_viewport": { "width": 640.0, "height": 450.0 }
                }]
            }"#,
        )
        .expect("request syntax is valid");
        let Step::Launch(launch) = &request.steps[0] else {
            panic!("first step must be launch");
        };
        assert!(launch.viewport_size().is_err());
    }

    #[test]
    fn diagram_capture_fixture_records_the_canonical_content_rect() {
        let request: Request = serde_json::from_str(include_str!(
            "../../examples/sample-diagrams-canonical-capture.json"
        ))
        .expect("valid diagram capture fixture");
        assert_eq!(request.fixture.settings.theme.as_deref(), Some("dark"));
        assert_eq!(
            request.fixture.settings.preset.as_deref(),
            Some("KatanaDark")
        );
        assert_eq!(request.fixture.settings.font_size, Some(14.0));
        assert_eq!(
            request.fixture.settings.preview_show_diagram_controls,
            Some(false)
        );
        assert!(request.steps.iter().any(|step| matches!(step,
            Step::RecordPreviewGeometry(record)
                if record.expected_content_viewport.width == 1187
                    && record.expected_content_viewport.height == 2225
                    && record.expected_scroll_y == 0.0
        )));
    }

    #[test]
    fn typography_capture_fixture_records_the_same_frame_as_geometry() {
        let request: Request = serde_json::from_str(include_str!(
            "../../examples/sample-typography-canonical-capture.json"
        ))
        .expect("valid typography capture fixture");
        assert_eq!(request.fixture.settings.theme.as_deref(), Some("light"));
        assert_eq!(
            request.fixture.settings.preset.as_deref(),
            Some("KatanaLight")
        );
        assert!(request.steps.iter().any(|step| matches!(step,
            Step::RecordPreviewGeometry(record)
                if record.full_screenshot_output_name.as_deref() == Some("sample-typography-full")
                    && record.expected_content_viewport.width == 1187
                    && record.expected_content_viewport.height == 2225
        )));
    }
