use crate::request::{Fixture, FixtureSettings, WorkspaceFile};
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub struct FixtureEnv {
    pub config_dir: PathBuf,
    /// None means "launch with no workspace" (shows onboarding/welcome state).
    pub workspace_dir: Option<PathBuf>,
}

pub fn setup(fixture: &Fixture, tmp_root: &Path) -> Result<FixtureEnv> {
    if let Some(size) = fixture.settings.font_size {
        anyhow::ensure!(
            size.is_finite() && (8.0..=32.0).contains(&size),
            "fixture font_size must be between 8 and 32"
        );
    }
    let home_dir = tmp_root.join("home");
    std::fs::create_dir_all(&home_dir)?;

    let workspace_dir = if fixture.workspace_files.is_empty() && fixture.workspace_dir.is_none() {
        None
    } else {
        let dir = tmp_root.join("workspace");
        std::fs::create_dir_all(&dir)?;
        let resolved = match &fixture.workspace_dir {
            Some(p) => {
                let r = PathBuf::from(p)
                    .canonicalize()
                    .with_context(|| format!("fixture.workspace_dir not found: {p}"))?;
                anyhow::ensure!(r.is_dir(), "fixture.workspace_dir is not a directory: {p}");
                r
            }
            None => {
                for wf in &fixture.workspace_files {
                    write_workspace_file(wf, &dir)?;
                }
                dir
            }
        };
        Some(resolved)
    };

    let cfg_dir = config_dir(&home_dir);
    std::fs::create_dir_all(&cfg_dir)?;
    let settings_json = build_settings_json(&fixture.settings, workspace_dir.as_deref());
    let mut settings_value: serde_json::Value = serde_json::from_str(&settings_json)?;
    if let Some(size) = fixture.settings.font_size {
        settings_value["font"] = serde_json::json!({ "size": size });
    }
    let settings_json = serde_json::to_vec_pretty(&settings_value)?;
    std::fs::write(cfg_dir.join("settings.json"), settings_json)?;

    Ok(FixtureEnv {
        config_dir: cfg_dir,
        workspace_dir,
    })
}

fn write_workspace_file(file: &WorkspaceFile, workspace_dir: &Path) -> Result<()> {
    let dest = fixture_destination(file.name(), workspace_dir)?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating fixture dir for {}", file.name()))?;
    }

    match file {
        WorkspaceFile::Text { name, content } => std::fs::write(&dest, content)
            .with_context(|| format!("writing fixture file {name}"))?,
        WorkspaceFile::Copy { name, source } => {
            let source = PathBuf::from(source)
                .canonicalize()
                .with_context(|| format!("copy source not found for fixture file {name}"))?;
            std::fs::copy(source, &dest).with_context(|| format!("copying fixture file {name}"))?;
        }
    }

    Ok(())
}

fn fixture_destination(name: &str, workspace_dir: &Path) -> Result<PathBuf> {
    let path = Path::new(name);
    anyhow::ensure!(
        !name.is_empty()
            && !name.contains(['\\', ':'])
            && path
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_))),
        "fixture filename must be a relative workspace path: {name}"
    );
    let mut dest = workspace_dir.canonicalize()?;
    for part in path.components() {
        dest.push(part.as_os_str());
        match std::fs::symlink_metadata(&dest) {
            Ok(metadata) => anyhow::ensure!(
                !metadata.file_type().is_symlink(),
                "fixture destination must not follow a symlink: {name}"
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error).context("checking fixture destination"),
        }
    }
    Ok(dest)
}

fn config_dir(home: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        home.join("Library")
            .join("Application Support")
            .join("KatanA")
    } else if cfg!(target_os = "windows") {
        home.join("AppData").join("Roaming").join("KatanA")
    } else {
        home.join(".config").join("KatanA")
    }
}
