use super::*;

#[test]
fn backend_output_converts_to_existing_diagram_result() {
    match DiagramBackendOutput::HtmlFragment("<svg></svg>".to_string()).into_diagram_result() {
        DiagramResult::Ok(html) => assert_eq!(html, "<svg></svg>"),
        other => panic!("unexpected result: {other:?}"),
    }
    match DiagramBackendOutput::Png(vec![1, 2, 3]).into_diagram_result() {
        DiagramResult::OkPng(bytes) => assert_eq!(bytes, vec![1, 2, 3]),
        other => panic!("unexpected result: {other:?}"),
    }
}

#[test]
fn backend_render_failure_preserves_source_and_error() {
    match (DiagramBackendError::RenderFailed {
        message: "render failed".to_string(),
    })
    .into_diagram_result("graph TD; A-->B")
    {
        DiagramResult::Err { source, error } => {
            assert_eq!(source, "graph TD; A-->B");
            assert_eq!(error, "render failed");
        }
        other => panic!("unexpected result: {other:?}"),
    }
}

#[test]
fn backend_missing_command_preserves_tool_hint_and_source() {
    match (DiagramBackendError::CommandNotFound {
        tool_name: "renderer".to_string(),
        install_hint: "install renderer".to_string(),
    })
    .into_diagram_result("graph TD; A-->B")
    {
        DiagramResult::CommandNotFound {
            tool_name,
            install_hint,
            source,
        } => {
            assert_eq!(tool_name, "renderer");
            assert_eq!(install_hint, "install renderer");
            assert_eq!(source, "graph TD; A-->B");
        }
        other => panic!("unexpected result: {other:?}"),
    }
}

#[test]
fn backend_not_installed_preserves_kind_and_message() {
    match (DiagramBackendError::NotInstalled {
        kind: "PlantUML".to_string(),
        message: "runtime unavailable".to_string(),
    })
    .into_diagram_result("ignored")
    {
        DiagramResult::NotInstalled { kind, message } => {
            assert_eq!(kind, "PlantUML");
            assert_eq!(message, "runtime unavailable");
        }
        other => panic!("unexpected result: {other:?}"),
    }
}
