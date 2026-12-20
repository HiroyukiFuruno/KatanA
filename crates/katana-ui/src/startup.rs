use katana_core::ai::AiProviderRegistry;
use katana_core::plugin::PluginRegistry;
use katana_platform::{JsonFileRepository, SettingsService};
use katana_ui::app_state::AppState;
pub(super) struct Startup {
    state: AppState,
    language: String,
    icon_pack: String,
    icons: katana_platform::settings::types::icon::IconSettings,
}

impl Startup {
    pub(super) fn load() -> Self {
        let ai_registry = AiProviderRegistry::new();

        let plugin_registry = PluginRegistry::new();

        let (settings, save_worker) = load_settings();
        let runtime_language =
            settings.resolve_effective_language(katana_platform::OsLocaleOps::get_default_language);
        let saved_icon_pack = settings.settings().theme.icon_pack.clone();
        let saved_icon_settings = settings.settings().icon.clone();
        let state = build_state(ai_registry, plugin_registry, settings, save_worker);
        Startup {
            state,
            language: runtime_language,
            icon_pack: saved_icon_pack,
            icons: saved_icon_settings,
        }
    }

    pub(super) fn initialize(self, ctx: &egui::Context) -> AppState {
        super::GuiSetupOps::setup_fonts(ctx);
        katana_ui::svg_loader::KatanaSvgLoader::install(ctx);
        egui_extras::install_image_loaders(ctx);
        katana_ui::icon::IconRegistry::install_pack_by_id(ctx, &self.icon_pack, &self.icons);
        katana_ui::i18n::I18nOps::set_language(&self.language);

        self.state
    }
}
fn load_settings() -> (SettingsService, std::sync::Arc<katana_platform::SaveWorker>) {
    let repo = JsonFileRepository::with_default_path();
    let save_worker = std::sync::Arc::new(katana_platform::SaveWorker::new("katana-save-worker"));
    let mut settings = SettingsService::with_save_worker(Box::new(repo), save_worker.clone());

    settings.apply_os_default_theme();
    settings.apply_os_default_language();

    (settings, save_worker)
}
fn build_state(
    ai_registry: AiProviderRegistry,
    plugin_registry: PluginRegistry,
    settings: SettingsService,
    save_worker: std::sync::Arc<katana_platform::SaveWorker>,
) -> AppState {
    let cache = std::sync::Arc::new(katana_platform::DefaultCacheService::default());
    let global_workspace = katana_platform::workspace::GlobalWorkspaceService::with_save_worker(
        Box::new(katana_platform::workspace::JsonWorkspaceRepository::with_default_path()),
        save_worker,
    );
    AppState::new_with_workspace(
        ai_registry,
        plugin_registry,
        settings,
        cache,
        global_workspace,
    )
}
