#[cfg(all(target_os = "macos", not(test)))]
use super::ffi;

#[cfg(all(target_os = "macos", not(test)))]
pub(super) fn update_from_i18n() {
    MenuLabels::current().update();
}
#[cfg(all(target_os = "macos", not(test)))]
struct MenuLabels {
    file: std::ffi::CString,
    open_workspace: std::ffi::CString,
    open_file: std::ffi::CString,
    save: std::ffi::CString,
    settings: std::ffi::CString,
    preferences: std::ffi::CString,
    language: std::ffi::CString,
    about: std::ffi::CString,
    quit: std::ffi::CString,
    check_updates: std::ffi::CString,
    help: std::ffi::CString,
    release_notes: std::ffi::CString,
    command_palette: std::ffi::CString,
    view: std::ffi::CString,
    demo: std::ffi::CString,
    welcome_screen: std::ffi::CString,
    user_guide: std::ffi::CString,
    close_workspace: std::ffi::CString,
    explorer: std::ffi::CString,
    refresh_explorer: std::ffi::CString,
    close_all: std::ffi::CString,
    github: std::ffi::CString,
    refresh_document: std::ffi::CString,
    zoom_in: std::ffi::CString,
    zoom_out: std::ffi::CString,
}
#[cfg(all(target_os = "macos", not(test)))]
impl MenuLabels {
    fn current() -> Self {
        let msgs = crate::i18n::I18nOps::get();
        let mk = |s: &str| std::ffi::CString::new(s).unwrap_or_default();
        Self {
            file: mk(&msgs.menu.file),
            open_workspace: mk(&msgs.menu.open_workspace),
            open_file: mk(&msgs.action.open_file),
            save: mk(&msgs.menu.save),
            settings: mk(&msgs.menu.settings),
            preferences: mk(&format!("{}…", msgs.menu.settings)),
            language: mk(&msgs.menu.language),
            about: mk(&msgs.menu.about),
            quit: mk(&msgs.menu.quit),
            check_updates: mk(&msgs.menu.check_updates),
            help: mk(&msgs.menu.help),
            release_notes: mk(&msgs.menu.release_notes),
            command_palette: mk(&msgs.menu.command_palette),
            view: mk(&msgs.menu.view),
            demo: mk(&msgs.menu.demo),
            welcome_screen: mk(&msgs.menu.welcome_screen),
            user_guide: mk(&msgs.menu.user_guide),
            close_workspace: mk(&msgs.menu.close_workspace),
            explorer: mk(&msgs.search.command_explorer),
            refresh_explorer: mk(&msgs.search.command_refresh_explorer),
            close_all: mk(&msgs.search.command_close_all),
            github: mk(&msgs.menu.github),
            refresh_document: mk(&msgs.action.refresh_document),
            zoom_in: mk(&msgs.menu.zoom_in),
            zoom_out: mk(&msgs.menu.zoom_out),
        }
    }
    /* WHY: すべての文字列をネイティブ側の呼び出しが終わるまで保持する。 */
    fn update(&self) {
        unsafe {
            ffi::katana_update_menu_strings(
                self.file.as_ptr(),
                self.open_workspace.as_ptr(),
                self.open_file.as_ptr(),
                self.save.as_ptr(),
                self.settings.as_ptr(),
                self.preferences.as_ptr(),
                self.language.as_ptr(),
                self.about.as_ptr(),
                self.quit.as_ptr(),
                self.check_updates.as_ptr(),
                self.help.as_ptr(),
                self.release_notes.as_ptr(),
                self.command_palette.as_ptr(),
                self.view.as_ptr(),
                self.demo.as_ptr(),
                self.welcome_screen.as_ptr(),
                self.user_guide.as_ptr(),
                self.close_workspace.as_ptr(),
                self.explorer.as_ptr(),
                self.refresh_explorer.as_ptr(),
                self.close_all.as_ptr(),
                self.github.as_ptr(),
                self.refresh_document.as_ptr(),
                self.zoom_in.as_ptr(),
                self.zoom_out.as_ptr(),
            );
        }
    }
}
