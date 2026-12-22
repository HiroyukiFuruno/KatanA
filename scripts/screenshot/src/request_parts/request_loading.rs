fn default_wait_seconds() -> f64 {
    3.0
}

fn default_async_assert_timeout_seconds() -> f64 {
    10.0
}

fn default_open_file_wait() -> f64 {
    1.0
}

const SUPPORTED_SCHEMA_VERSION: &str = "1";

pub fn load(path: &std::path::Path) -> anyhow::Result<Request> {
    let json = std::fs::read_to_string(path)?;
    let req: Request = serde_json::from_str(&json)?;
    anyhow::ensure!(
        req.schema_version == SUPPORTED_SCHEMA_VERSION,
        "unsupported schema_version {:?}, expected {:?}",
        req.schema_version,
        SUPPORTED_SCHEMA_VERSION,
    );
    anyhow::ensure!(!req.name.is_empty(), "request.name must not be empty");
    anyhow::ensure!(!req.steps.is_empty(), "request.steps must not be empty");
    for step in &req.steps {
        if let Step::Launch(launch) = step {
            launch.viewport_size()?;
        }
    }
    Ok(req)
}
