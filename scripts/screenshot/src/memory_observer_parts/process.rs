fn epoch_ms() -> Result<u128> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock is before UNIX epoch")?
        .as_millis())
}

fn validate_phase(phase: &str) -> Result<()> {
    ensure!(
        !phase.is_empty() && phase.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
        "invalid memory diagnostic phase"
    );
    Ok(())
}

fn spawn_command(path: &str, args: &[String], stdout: File, stderr: File) -> Result<Child> {
    katana_core::system::ProcessService::create_command(path)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr))
        .spawn()
        .with_context(|| format!("failed to start {path}"))
}

fn execute_command(
    path: &str,
    args: &[String],
    stdout: File,
    stderr: File,
    stdout_path: &Path,
    stderr_path: &Path,
) -> Result<CommandResult> {
    let mut child = spawn_command(path, args, stdout, stderr)?;
    wait_bounded(&mut child, stdout_path, stderr_path)
}

fn new_output_file(path: &Path) -> Result<File> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("cannot create diagnostic output {}", path.display()))
}

fn wait_bounded(
    child: &mut Child,
    stdout_path: &Path,
    stderr_path: &Path,
) -> Result<CommandResult> {
    let deadline = Instant::now() + OBSERVER_TIMEOUT;
    loop {
        let over_limit = match output_limit_exceeded(stdout_path, stderr_path) {
            Ok(value) => value,
            Err(error) => return Err(reap_after_error(child, error)),
        };
        if over_limit {
            let status = stop_and_reap(child)?;
            return Ok(CommandResult {
                status,
                timed_out: false,
                output_limit_exceeded: true,
            });
        }
        let waited = match child.try_wait() {
            Ok(status) => status,
            Err(error) => return Err(reap_after_error(child, error.into())),
        };
        if let Some(status) = waited {
            return Ok(CommandResult {
                status,
                timed_out: false,
                output_limit_exceeded: false,
            });
        }
        if Instant::now() >= deadline {
            let status = stop_and_reap(child)?;
            return Ok(CommandResult {
                status,
                timed_out: true,
                output_limit_exceeded: false,
            });
        }
        sleep(POLL_INTERVAL);
    }
}

fn output_limit_exceeded(stdout: &Path, stderr: &Path) -> Result<bool> {
    let stdout_bytes = std::fs::metadata(stdout)?.len();
    let stderr_bytes = std::fs::metadata(stderr)?.len();
    Ok(stdout_bytes > MAX_OUTPUT_BYTES
        || stderr_bytes > MAX_OUTPUT_BYTES
        || stdout_bytes + stderr_bytes > MAX_OUTPUT_BYTES)
}

fn stop_and_reap(child: &mut Child) -> Result<ExitStatus> {
    match child.kill() {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error).context("failed to stop memory diagnostic command"),
    }
    child
        .wait()
        .context("failed to reap memory diagnostic command")
}

fn reap_after_error(child: &mut Child, error: anyhow::Error) -> anyhow::Error {
    match stop_and_reap(child) {
        Ok(_) => anyhow::anyhow!("memory diagnostic wait failed: {error}"),
        Err(reap_error) => {
            anyhow::anyhow!("memory diagnostic wait failed: {error}; reap failed: {reap_error}")
        }
    }
}
