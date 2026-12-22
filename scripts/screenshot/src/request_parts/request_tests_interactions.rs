    #[test]
    fn runtime_resource_steps_deserialize_progress_and_idle_bounds()
    -> Result<(), Box<dyn std::error::Error>> {
        let request = serde_json::from_str::<Request>(
            r#"{
                "schema_version": "1",
                "name": "runtime-resource-cycle",
                "steps": [
                    { "type": "record_runtime_snapshot", "name": "idle" },
                    {
                        "type": "action",
                        "action": { "close_active_document": { "wait_seconds": 0.5 } }
                    },
                    {
                        "type": "action",
                        "action": {
                            "run_mixed_document_cycles": {
                                "html_file_name": "representative.html",
                                "document_file_name": "representative.xlsx",
                                "cycles": 10,
                                "html_timeout_seconds": 10.0,
                                "document_timeout_seconds": 15.0,
                                "close_timeout_seconds": 5.0,
                                "expected_document_format": "xlsx",
                                "expected_document_item_count": 2,
                                "expected_document_node_kind": "Grid"
                            }
                        }
                    },
                    {
                        "type": "assert_runtime_snapshot",
                        "baseline": "idle",
                        "max_rss_delta_kib": 65536,
                        "min_ui_frame_delta": 10,
                        "min_html_frames_observed": 10,
                        "min_document_frames_observed": 10,
                        "max_previews": 0,
                        "max_html_surfaces": 0,
                        "max_document_surfaces": 0,
                        "max_office_workers": 0,
                        "max_frames": 0,
                        "max_textures": 0,
                        "max_cache_entries": 0
                    }
                ]
            }"#,
        )?;

        assert!(matches!(
            &request.steps[0],
            Step::RecordRuntimeSnapshot(step) if step.name == "idle"
        ));
        assert!(matches!(
            &request.steps[1],
            Step::Action(action)
                if action.action == (UiAction::CloseActiveDocument { wait_seconds: 0.5 })
        ));
        assert!(matches!(
            &request.steps[2],
            Step::Action(action)
                if matches!(
                    &action.action,
                    UiAction::RunMixedDocumentCycles {
                        cycles: 10,
                        expected_document_item_count: 2,
                        ..
                    }
                )
        ));
        assert!(matches!(
            &request.steps[3],
            Step::AssertRuntimeSnapshot(step)
                if step.min_html_frames_observed == 10
                    && step.min_document_frames_observed == 10
                    && step.max_office_workers == 0
        ));
        Ok(())
    }

    #[test]
    fn multi_format_fixture_uses_real_xlsx_tab_click_and_frame_assertion()
    -> Result<(), Box<dyn std::error::Error>> {
        let request: Request = serde_json::from_str(include_str!(
            "../../examples/v0-22-38-multi-format-documents.json"
        ))?;
        let xlsx_click = request.steps.iter().any(|step| {
            matches!(
                step,
                Step::Action(action)
                    if matches!(
                        &action.action,
                        UiAction::ClickNode {
                            label,
                            button: super::ClickButton::Primary,
                            ..
                        } if label == "Notes"
                    )
            )
        });
        let frame_assertion = request.steps.iter().any(|step| {
            matches!(
                step,
                Step::AssertDocumentFrame(assertion)
                    if assertion.format == "xlsx"
                        && assertion.item_count == 2
                        && assertion.node_kind == "Grid"
                        && assertion.active_index == 1
            )
        });
        assert!(xlsx_click, "fixture must click the bottom sheet rail");
        assert!(
            frame_assertion,
            "fixture must assert the selected sheet index"
        );
        Ok(())
    }

    #[test]
    fn scroll_steps_accept_horizontal_and_vertical_directions()
    -> Result<(), Box<dyn std::error::Error>> {
        let request = serde_json::from_str::<Request>(
            r#"{
                "schema_version": "1",
                "name": "four-axis-scroll",
                "steps": [
                    { "type": "scroll", "direction": "up", "pixels": 10.0, "duration_seconds": 0.1 },
                    { "type": "scroll", "direction": "down", "pixels": 10.0, "duration_seconds": 0.1 },
                    { "type": "scroll", "direction": "left", "pixels": 10.0, "duration_seconds": 0.1 },
                    { "type": "scroll", "direction": "right", "pixels": 10.0, "duration_seconds": 0.1 }
                ]
            }"#,
        )?;
        let directions = request
            .steps
            .iter()
            .filter_map(|step| match step {
                Step::Scroll(scroll) => Some(scroll.direction),
                _ => None,
            })
            .collect::<Vec<_>>();

        assert_eq!(
            directions,
            vec![
                ScrollDirection::Up,
                ScrollDirection::Down,
                ScrollDirection::Left,
                ScrollDirection::Right,
            ]
        );
        Ok(())
    }
