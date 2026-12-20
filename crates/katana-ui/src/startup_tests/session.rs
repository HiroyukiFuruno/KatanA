use crate::startup::Startup;
use katana_platform::workspace::{
    GlobalWorkspaceRepository, GlobalWorkspaceState, JsonWorkspaceRepository,
};
use katana_platform::{AppSettings, JsonFileRepository, SettingsRepository};
use katana_ui::{IconRegistry, i18n::I18nOps, svg_loader::KatanaSvgLoader};
use std::path::Path;

const CHILD: &str = "KATANA_STARTUP_TEST_CONFIG";

#[test]
fn restores_persisted_session_before_the_first_frame() {
    /* WHY: 言語はプロセス全体で共有されるため、設定の復元は専用ディレクトリと子プロセスで検査する。 */
    if let Some(directory) = std::env::var_os(CHILD) {
        assert_eq!(
            std::env::var_os("KATANA_CONFIG_DIR"),
            Some(directory.clone())
        );
        verify_startup(Path::new(&directory));
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    save_session(directory.path());
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "startup_tests::session::restores_persisted_session_before_the_first_frame",
        ])
        .env(CHILD, directory.path())
        .env("KATANA_CONFIG_DIR", directory.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("1 passed"), "{stdout}");
}

fn save_session(directory: &Path) {
    let mut settings = AppSettings {
        language: "ja".to_owned(),
        ..AppSettings::default()
    };
    settings.theme.icon_pack = "feather".to_owned();
    settings.icon.colorful_vendor_icons = false;
    JsonFileRepository::new(directory.join("settings.json"))
        .save(&settings)
        .unwrap();
    let workspace = GlobalWorkspaceState {
        persisted: vec![directory.to_string_lossy().into_owned()],
        ..GlobalWorkspaceState::default()
    };
    JsonWorkspaceRepository::new(directory.join("workspace.json"))
        .save(&workspace)
        .unwrap();
}

fn verify_startup(directory: &Path) {
    I18nOps::set_language("en");
    let ctx = egui::Context::default();
    let state = Startup::load().initialize(&ctx);
    assert_eq!(state.config.settings.settings().language, "ja");
    assert_eq!(I18nOps::get_language(), "ja");
    assert_eq!(
        state.global_workspace.state().persisted,
        [directory.to_string_lossy()]
    );
    assert!(ctx.is_loader_installed(KatanaSvgLoader::ID));
    assert_eq!(IconRegistry::get_default_pack_id(&ctx), "feather");
    assert!(!IconRegistry::is_colorful_vendor_icons(&ctx));
}
