use super::types::GlobalWorkspaceState;
use std::path::PathBuf;

pub trait GlobalWorkspaceRepository: Send + Sync {
    fn load(&self) -> GlobalWorkspaceState;
    /// # Errors
    /// Returns an error if the workspace state cannot be serialized or written to disk.
    fn save(&self, state: &GlobalWorkspaceState) -> anyhow::Result<()>;
    fn is_ephemeral(&self) -> bool {
        false
    }
}

pub struct JsonWorkspaceRepository {
    pub(crate) path: PathBuf,
}

impl JsonWorkspaceRepository {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn with_default_path() -> Self {
        Self::new(crate::config_path::AppConfigPath::resolve().join("workspace.json"))
    }
}

impl GlobalWorkspaceRepository for JsonWorkspaceRepository {
    fn load(&self) -> GlobalWorkspaceState {
        match std::fs::read_to_string(&self.path) {
            Ok(json_str) => match serde_json::from_str::<GlobalWorkspaceState>(&json_str) {
                Ok(state) if state.persisted.is_empty() && state.histories.is_empty() => {
                    /* WHY: Fallback to migration if the file exists but is effectively empty. */
                    self.try_migrate_v0_2_0().unwrap_or(state)
                }
                Ok(state) => state,
                Err(e) => {
                    tracing::error!(
                        "Failed to deserialize workspace state: {}. Path: {:?}",
                        e,
                        self.path
                    );
                    GlobalWorkspaceState::default()
                }
            },
            Err(e) => {
                tracing::debug!(
                    "Failed to read workspace state (might not exist yet): {}. Path: {:?}",
                    e,
                    self.path
                );

                /* WHY: Fallback migration from v0.2.0 settings.json */
                self.try_migrate_v0_2_0().unwrap_or_default()
            }
        }
    }

    fn save(&self, state: &GlobalWorkspaceState) -> anyhow::Result<()> {
        if let Some(parent) = self.path.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent)?;
        }

        let json_str = serde_json::to_string_pretty(state)?;
        std::fs::write(&self.path, json_str)?;
        Ok(())
    }
}

impl JsonWorkspaceRepository {
    fn try_migrate_v0_2_0(&self) -> Option<GlobalWorkspaceState> {
        let parent = self.path.parent()?;
        let settings_path = parent.join("settings.json");

        if !settings_path.exists() {
            return None;
        }

        let content = std::fs::read_to_string(&settings_path).ok()?;
        let value: serde_json::Value = serde_json::from_str(&content).ok()?;
        let workspace = value.get("workspace")?;
        let persisted = Self::legacy_paths(workspace, "persisted");
        let histories = Self::legacy_paths(workspace, "histories");
        if persisted.is_none() && histories.is_none() {
            return None;
        }
        let mut migrated = GlobalWorkspaceState::default();
        if let Some(paths) = persisted {
            migrated.persisted = paths;
        }
        if let Some(paths) = histories {
            migrated.histories = paths;
        }
        tracing::info!("Migrated workspace state from v0.2.0 settings.json");
        Some(migrated)
    }

    fn legacy_paths(workspace: &serde_json::Value, field: &str) -> Option<Vec<String>> {
        let entries = workspace.get(field)?.as_array()?;
        Some(
            entries
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect(),
        )
    }
}

pub struct InMemoryWorkspaceRepository {
    state: std::sync::Mutex<GlobalWorkspaceState>,
}

impl InMemoryWorkspaceRepository {
    pub fn new(state: GlobalWorkspaceState) -> Self {
        Self {
            state: std::sync::Mutex::new(state),
        }
    }
}

impl Default for InMemoryWorkspaceRepository {
    fn default() -> Self {
        Self::new(GlobalWorkspaceState::default())
    }
}

impl GlobalWorkspaceRepository for InMemoryWorkspaceRepository {
    fn load(&self) -> GlobalWorkspaceState {
        self.state.lock().unwrap().clone()
    }

    fn save(&self, state: &GlobalWorkspaceState) -> anyhow::Result<()> {
        *self.state.lock().unwrap() = state.clone();
        Ok(())
    }

    fn is_ephemeral(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod regression_tests;
