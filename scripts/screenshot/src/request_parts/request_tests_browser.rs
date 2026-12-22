    #[test]
    fn browser_input_burst_action_requires_explicit_count_and_timeout()
    -> Result<(), Box<dyn std::error::Error>> {
        let request = serde_json::from_str::<Request>(
            r#"{
                "schema_version": "1",
                "name": "browser-input-burst",
                "steps": [{
                    "type": "action",
                    "action": {
                        "burst_html_input": {
                            "count": 4097,
                            "timeout_seconds": 10.0
                        }
                    }
                }]
            }"#,
        )?;

        assert!(matches!(
            &request.steps[0],
            Step::Action(action)
                if action.action == UiAction::BurstHtmlInput {
                    count: 4_097,
                    timeout_seconds: 10.0
                }
        ));
        Ok(())
    }

    #[test]
    fn document_evidence_steps_deserialize_frame_contract_and_navigation()
    -> Result<(), Box<dyn std::error::Error>> {
        let request = serde_json::from_str::<Request>(
            r#"{
                "schema_version": "1",
                "name": "document-evidence",
                "steps": [
                    {
                        "type": "open_file",
                        "file_name": "representative.xlsx",
                        "wait_seconds": 30.0,
                        "wait_for_document_frame": true,
                        "max_first_frame_seconds": 10.0,
                        "expected_document_format": "xlsx",
                        "expected_document_item_count": 2,
                        "expected_document_node_kind": "Grid"
                    },
                    {
                        "type": "action",
                        "action": {
                            "document_next": { "timeout_seconds": 10.0 }
                        }
                    },
                    {
                        "type": "action",
                        "action": {
                            "open_fixture_document_url": {
                                "path": "/documents/representative.pdf",
                                "timeout_seconds": 20.0,
                                "expected_document_format": "pdf",
                                "expected_document_item_count": 13,
                                "expected_document_node_kind": "Page"
                            }
                        }
                    },
                    {
                        "type": "action",
                        "action": {
                            "open_fixture_document_error_url": {
                                "path": "/documents/engine-failure.pdf",
                                "timeout_seconds": 10.0,
                                "expected_error_contains": "Layer: KDV worker"
                            }
                        }
                    },
                    {
                        "type": "action",
                        "action": {
                            "open_fixture_url": {
                                "path": "/oversized.pdf",
                                "wait_seconds": 10.0,
                                "expected_error_contains": "limit is 268435456 bytes"
                            }
                        }
                    }
                ]
            }"#,
        )?;

        assert!(matches!(
            &request.steps[0],
            Step::OpenFile(step)
                if step.wait_for_document_frame
                    && step.expected_document_format.as_deref() == Some("xlsx")
                    && step.expected_document_item_count == Some(2)
                    && step.expected_document_node_kind.as_deref() == Some("Grid")
        ));
        assert!(matches!(
            &request.steps[1],
            Step::Action(action)
                if action.action == UiAction::DocumentNext {
                    timeout_seconds: 10.0
                }
        ));
        assert!(matches!(
            &request.steps[2],
            Step::Action(action)
                if matches!(
                    &action.action,
                    UiAction::OpenFixtureDocumentUrl {
                        path,
                        expected_document_format,
                        expected_document_item_count: 13,
                        expected_document_node_kind,
                        ..
                    } if path == "/documents/representative.pdf"
                        && expected_document_format == "pdf"
                        && expected_document_node_kind == "Page"
                )
        ));
        assert!(matches!(
            &request.steps[3],
            Step::Action(action)
                if matches!(
                    &action.action,
                    UiAction::OpenFixtureDocumentErrorUrl {
                        path,
                        expected_error_contains,
                        ..
                    } if path == "/documents/engine-failure.pdf"
                        && expected_error_contains == "Layer: KDV worker"
                )
        ));
        assert!(matches!(
            &request.steps[4],
            Step::Action(action)
                if matches!(
                    &action.action,
                    UiAction::OpenFixtureUrl {
                        path,
                        expected_error_contains: Some(expected),
                        ..
                    } if path == "/oversized.pdf"
                        && expected == "limit is 268435456 bytes"
                )
        ));
        Ok(())
    }
