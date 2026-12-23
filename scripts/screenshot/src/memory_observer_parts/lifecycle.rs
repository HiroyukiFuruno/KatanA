impl MemoryObserver {
    pub fn new(enabled: bool, output_dir: &Path) -> Result<Self> {
        if enabled && !cfg!(target_os = "macos") {
            bail!("--memory-diagnostics is supported only on macOS")
        }
        let output_dir = if enabled {
            output_dir.canonicalize().with_context(|| {
                format!(
                    "cannot canonicalize diagnostic output {}",
                    output_dir.display()
                )
            })?
        } else {
            output_dir.to_path_buf()
        };
        Ok(Self {
            output_dir,
            parent_pid: std::process::id(),
            enabled,
            sequence: 0,
        })
    }

    pub fn observe(&mut self, step_index: usize, phase: &str) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        validate_phase(phase)?;
        let stem = self.next_stem(step_index, phase);
        let (vmmap, heap) = self.run_pair(step_index, phase, &stem)?;
        ensure!(
            vmmap.status.success()
                && heap.status.success()
                && !vmmap.timed_out
                && !heap.timed_out
                && !vmmap.output_limit_exceeded
                && !heap.output_limit_exceeded,
            "memory diagnostic command failed for {stem}"
        );
        Ok(())
    }

    fn next_stem(&mut self, step_index: usize, phase: &str) -> String {
        let sequence = self.sequence;
        self.sequence = self.sequence.saturating_add(1);
        format!("memory-step-{step_index:04}-{sequence:04}-{phase}")
    }

    fn run_pair(
        &self,
        step_index: usize,
        phase: &str,
        stem: &str,
    ) -> Result<(CommandResult, CommandResult)> {
        let started = epoch_ms()?;
        let vmmap = self.observe_command(CommandSpec {
            step_index,
            phase,
            observer_started_at_ms: started,
            path: VMMAP,
            option: "-summary",
            stem,
            name: "vmmap",
        })?;
        let heap = self.observe_command(CommandSpec {
            step_index,
            phase,
            observer_started_at_ms: started,
            path: HEAP,
            option: "-s",
            stem,
            name: "heap",
        })?;
        Ok((vmmap, heap))
    }

    fn observe_command(&self, spec: CommandSpec<'_>) -> Result<CommandResult> {
        let args = vec![spec.option.into(), self.parent_pid.to_string()];
        self.run_command(spec, args)
    }

    fn run_command(&self, spec: CommandSpec<'_>, args: Vec<String>) -> Result<CommandResult> {
        let (stdout, stderr) = self.open_output_files(spec.stem, spec.name)?;
        let command_started_at_ms = epoch_ms()?;
        let stdout_path = self
            .output_dir
            .join(format!("{}-{}.stdout", spec.stem, spec.name));
        let stderr_path = self
            .output_dir
            .join(format!("{}-{}.stderr", spec.stem, spec.name));
        let status = execute_command(spec.path, &args, stdout, stderr, &stdout_path, &stderr_path)?;
        let command_finished_at_ms = epoch_ms()?;
        let output_within_limit = !status.output_limit_exceeded;
        self.write_manifest(
            CommandRun {
                step_index: spec.step_index,
                phase: spec.phase,
                observer_started_at_ms: spec.observer_started_at_ms,
                args,
                path: spec.path,
                command_started_at_ms,
                command_finished_at_ms,
                timed_out: status.timed_out,
                status: status.status,
                output_within_limit,
                output_limit_exceeded: status.output_limit_exceeded,
            },
            spec.stem,
            spec.name,
        )?;
        ensure!(
            output_within_limit,
            "memory diagnostic output exceeded 8 MiB for {}-{}",
            spec.stem,
            spec.name
        );
        Ok(status)
    }

    fn write_manifest(&self, run: CommandRun<'_>, stem: &str, name: &str) -> Result<()> {
        let manifest = CommandManifest {
            diagnostic_only: true,
            output_root: self.output_dir.display().to_string(),
            step_index: run.step_index,
            phase: run.phase,
            parent_pid: self.parent_pid,
            observer_started_at_ms: run.observer_started_at_ms,
            observer_finished_at_ms: run.command_finished_at_ms,
            command_path: run.path,
            args: run.args,
            command_started_at_ms: run.command_started_at_ms,
            command_finished_at_ms: run.command_finished_at_ms,
            exit_status: format!("{:?}", run.status),
            timed_out: run.timed_out,
            output_within_limit: run.output_within_limit,
            output_limit_exceeded: run.output_limit_exceeded,
        };
        let manifest_path = self.output_dir.join(format!("{stem}-{name}.json"));
        let mut file = new_output_file(&manifest_path)?;
        file.write_all(&serde_json::to_vec_pretty(&manifest)?)
            .with_context(|| format!("cannot write {}", manifest_path.display()))?;
        Ok(())
    }

    fn open_output_files(&self, stem: &str, name: &str) -> Result<(File, File)> {
        let stdout_path = self.output_dir.join(format!("{stem}-{name}.stdout"));
        let stderr_path = self.output_dir.join(format!("{stem}-{name}.stderr"));
        let stdout = new_output_file(&stdout_path)?;
        let stderr = new_output_file(&stderr_path)?;
        Ok((stdout, stderr))
    }
}
