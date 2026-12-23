/// Called from Rust: Gets and resets the last menu action.
/// Return value: 0 = No action, otherwise = TAG_* constant.
int katana_poll_menu_action(void) {
    int action = g_last_action;
    g_last_action = 0;
    return action;
}

/// Called from Rust to dynamically update menu strings for i18n
void katana_update_menu_strings(
    const char* file,
    const char* open_workspace,
    const char* open_file,
    const char* save,
    const char* settings,
    const char* preferences,
    const char* language,
    const char* about,
    const char* quit,
    const char* check_updates,
    const char* help,
    const char* release_notes,
    const char* command_palette,
    const char* view,
    const char* demo,
    const char* welcome_screen,
    const char* user_guide,
    const char* close_workspace,
    const char* explorer,
    const char* refresh_explorer,
    const char* close_all,
    const char* github,
    const char* refresh_document,
    const char* zoom_in,
    const char* zoom_out
) {
    @autoreleasepool {
        if (g_file_menu && file) {
            [g_file_menu setTitle:[NSString stringWithUTF8String:file]];
        }
        if (g_open_workspace_item && open_workspace) {
            [g_open_workspace_item setTitle:[NSString stringWithUTF8String:open_workspace]];
        }
        if (g_open_file_item && open_file) {
            [g_open_file_item setTitle:[NSString stringWithUTF8String:open_file]];
        }
        if (g_close_workspace_item && close_workspace) {
            [g_close_workspace_item setTitle:[NSString stringWithUTF8String:close_workspace]];
        }
        if (g_save_item && save) {
            [g_save_item setTitle:[NSString stringWithUTF8String:save]];
        }
        if (g_view_menu && view) {
            [g_view_menu setTitle:[NSString stringWithUTF8String:view]];
        }
        if (g_explorer_item && explorer) {
            [g_explorer_item setTitle:[NSString stringWithUTF8String:explorer]];
        }
        if (g_refresh_explorer_item && refresh_explorer) {
            [g_refresh_explorer_item setTitle:[NSString stringWithUTF8String:refresh_explorer]];
        }
        if (g_close_all_item && close_all) {
            [g_close_all_item setTitle:[NSString stringWithUTF8String:close_all]];
        }
        if (g_command_palette_item && command_palette) {
            [g_command_palette_item setTitle:[NSString stringWithUTF8String:command_palette]];
            /* WHY: Also update the hidden parallel shortcut item if needed */
            for (NSMenuItem *item in [g_view_menu itemArray]) {
                if ([item tag] == TAG_COMMAND_PALETTE) {
                    [item setTitle:[NSString stringWithUTF8String:command_palette]];
                }
            }
        }
        if (g_settings_menu && settings) {
            [g_settings_menu setTitle:[NSString stringWithUTF8String:settings]];
        }
        if (g_preferences_item && preferences) {
            [g_preferences_item setTitle:[NSString stringWithUTF8String:preferences]];
        }
        if (g_language_menu && language) {
            [g_language_menu setTitle:[NSString stringWithUTF8String:language]];
        }
        if (g_about_item && about) {
            [g_about_item setTitle:[NSString stringWithUTF8String:about]];
        }
        if (g_check_updates_item && check_updates) {
            [g_check_updates_item setTitle:[NSString stringWithUTF8String:check_updates]];
        }
        if (g_quit_item && quit) {
            [g_quit_item setTitle:[NSString stringWithUTF8String:quit]];
        }
        if (g_help_menu && help) {
            [g_help_menu setTitle:[NSString stringWithUTF8String:help]];
        }
        if (g_release_notes_item && release_notes) {
            [g_release_notes_item setTitle:[NSString stringWithUTF8String:release_notes]];
        }
        if (g_welcome_item && welcome_screen) {
            [g_welcome_item setTitle:[NSString stringWithUTF8String:welcome_screen]];
        }
        if (g_guide_item && user_guide) {
            [g_guide_item setTitle:[NSString stringWithUTF8String:user_guide]];
        }
        if (g_github_item && github) {
            [g_github_item setTitle:[NSString stringWithUTF8String:github]];
        }
        if (g_demo_item && demo) {
            [g_demo_item setTitle:[NSString stringWithUTF8String:demo]];
        }
        /* WHY: Dynamically find items by tag for those we don't have global variables for yet. */
        for (NSMenuItem *item in [g_view_menu itemArray]) {
            if ([item tag] == TAG_REFRESH_DOCUMENT && refresh_document) {
                [item setTitle:[NSString stringWithUTF8String:refresh_document]];
            }
            if ([item tag] == TAG_ZOOM_IN && zoom_in) {
                [item setTitle:[NSString stringWithUTF8String:zoom_in]];
            }
            if ([item tag] == TAG_ZOOM_OUT && zoom_out) {
                [item setTitle:[NSString stringWithUTF8String:zoom_out]];
            }
        }
    }
}

void katana_update_menu_state(bool save_enabled, bool close_workspace_enabled, bool refresh_explorer_enabled, bool close_all_enabled, bool editor_focused) {
    @autoreleasepool {
        if (g_save_item) {
            [g_save_item setEnabled:(save_enabled ? YES : NO)];
        }
        if (g_close_workspace_item) {
            [g_close_workspace_item setEnabled:(close_workspace_enabled ? YES : NO)];
        }
        if (g_refresh_explorer_item) {
            [g_refresh_explorer_item setEnabled:(refresh_explorer_enabled ? YES : NO)];
        }
        if (g_close_all_item) {
            [g_close_all_item setEnabled:(close_all_enabled ? YES : NO)];
        }
        g_editor_focused_for_image_paste = editor_focused ? YES : NO;
        if (g_paste_clipboard_image_item) {
            [g_paste_clipboard_image_item setEnabled:NO];
            [g_paste_clipboard_image_item setKeyEquivalent:@""];
        }
    }
}

static NSImage *g_app_icon = nil;

/// Called from Rust: Sets the application and dock icon from PNG bytes.
void katana_set_app_icon_png(const unsigned char *png_data, unsigned long png_len) {
    @autoreleasepool {
        NSData *data = [NSData dataWithBytes:png_data length:png_len];
        NSImage *image = [[NSImage alloc] initWithData:data];
        if (image) {
            g_app_icon = image;
            [NSApp setApplicationIconImage:image];
        }
    }
}

/// Called from Rust: Gets the current user locale from macOS.
void katana_get_mac_locale(char *buf, size_t max_len) {
    if (buf == NULL || max_len == 0) return;
    buf[0] = '\0';
    @autoreleasepool {
        NSArray *languages = [NSLocale preferredLanguages];
        if (languages != nil && languages.count > 0) {
            NSString *preferred = languages[0];
            const char *utf8 = [preferred UTF8String];
            if (utf8) {
                strncpy(buf, utf8, max_len - 1);
                buf[max_len - 1] = '\0';
            }
        }
    }
}
