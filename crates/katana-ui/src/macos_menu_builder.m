/// Called from Rust at the very start of main(), before eframe creates the window.
/// Must be called before the window server registers the process to ensure
/// the Dock label shows "KatanA" instead of the binary name "katana".
void katana_set_process_name(void) {
    [[NSProcessInfo processInfo] setProcessName:@"KatanA"];
}

/// Called from Rust: Builds the native menu bar.
void katana_setup_native_menu(void) {
    g_target = [[KatanaMenuTarget alloc] init];
    SEL action = @selector(menuAction:);
    katana_install_clipboard_image_paste_monitor();

    /* WHY: --- Application Menu --- */
    NSMenu *appMenu = [[NSMenu alloc] initWithTitle:@"KatanA"];

    NSMenuItem *aboutItem = [[NSMenuItem alloc]
        initWithTitle:@"About KatanA"
        action:action
        keyEquivalent:@""];
    [aboutItem setTarget:g_target];
    [aboutItem setTag:TAG_ABOUT];
    [appMenu addItem:aboutItem];
    g_about_item = aboutItem;

    NSMenuItem *checkUpdatesItem = [[NSMenuItem alloc]
        initWithTitle:@"Check for Updates…"
        action:action
        keyEquivalent:@""];
    [checkUpdatesItem setTarget:g_target];
    [checkUpdatesItem setTag:TAG_CHECK_UPDATES];
    [appMenu addItem:checkUpdatesItem];
    g_check_updates_item = checkUpdatesItem;

    [appMenu addItem:[NSMenuItem separatorItem]];

    NSMenuItem *quitItem = [[NSMenuItem alloc]
        initWithTitle:@"Quit KatanA"
        action:@selector(terminate:)
        keyEquivalent:@"q"];
    [appMenu addItem:quitItem];
    g_quit_item = quitItem;

    NSMenuItem *appMenuItem = [[NSMenuItem alloc] initWithTitle:@"" action:nil keyEquivalent:@""];
    [appMenuItem setSubmenu:appMenu];

    /* WHY: --- File Menu --- */
    NSMenu *fileMenu = [[NSMenu alloc] initWithTitle:@"File"];
    g_file_menu = fileMenu;

    NSMenuItem *openItem = [[NSMenuItem alloc]
        initWithTitle:@"Open Workspace…"
        action:action
        keyEquivalent:@"o"];
    [openItem setTarget:g_target];
    [openItem setTag:TAG_OPEN_WORKSPACE];
    [fileMenu addItem:openItem];
    g_open_workspace_item = openItem;

    NSMenuItem *openFileItem = [[NSMenuItem alloc]
        initWithTitle:@"Open File…"
        action:action
        keyEquivalent:@""];
    [openFileItem setTarget:g_target];
    [openFileItem setTag:TAG_OPEN_FILE];
    [fileMenu addItem:openFileItem];
    g_open_file_item = openFileItem;

    NSMenuItem *closeWsItem = [[NSMenuItem alloc]
        initWithTitle:@"Close Workspace"
        action:action
        keyEquivalent:@""];
    [closeWsItem setTarget:g_target];
    [closeWsItem setTag:TAG_CLOSE_WORKSPACE];
    [fileMenu addItem:closeWsItem];
    g_close_workspace_item = closeWsItem;

    [fileMenu addItem:[NSMenuItem separatorItem]];

    NSMenuItem *saveItem = [[NSMenuItem alloc]
        initWithTitle:@"Save"
        action:action
        keyEquivalent:@"s"];
    [saveItem setTarget:g_target];
    [saveItem setTag:TAG_SAVE];
    [fileMenu addItem:saveItem];
    g_save_item = saveItem;

    NSMenuItem *fileMenuItem = [[NSMenuItem alloc] initWithTitle:@"" action:nil keyEquivalent:@""];
    [fileMenuItem setSubmenu:fileMenu];

    /* WHY: --- View Menu --- */
    NSMenu *viewMenu = [[NSMenu alloc] initWithTitle:@"View"];
    g_view_menu = viewMenu;

    NSMenuItem *paletteItem = [[NSMenuItem alloc]
        initWithTitle:@"Command Palette…"
        action:action
        keyEquivalent:@"k"];
    [paletteItem setTarget:g_target];
    [paletteItem setTag:TAG_COMMAND_PALETTE];
    [viewMenu addItem:paletteItem];

    [viewMenu addItem:[NSMenuItem separatorItem]];

    NSMenuItem *explorerItem = [[NSMenuItem alloc]
        initWithTitle:@"Explorer"
        action:action
        keyEquivalent:@"e"];
    [explorerItem setTarget:g_target];
    [explorerItem setTag:TAG_EXPLORER];
    [viewMenu addItem:explorerItem];
    g_explorer_item = explorerItem;

    NSMenuItem *refreshItem = [[NSMenuItem alloc]
        initWithTitle:@"Refresh Explorer"
        action:action
        keyEquivalent:@""];
    [refreshItem setTarget:g_target];
    [refreshItem setTag:TAG_REFRESH_EXPLORER];
    [viewMenu addItem:refreshItem];
    g_refresh_explorer_item = refreshItem;

    NSMenuItem *refreshDocItem = [[NSMenuItem alloc]
        initWithTitle:@"Refresh Document"
        action:action
        keyEquivalent:@"R"];
    [refreshDocItem setTarget:g_target];
    [refreshDocItem setTag:TAG_REFRESH_DOCUMENT];
    [viewMenu addItem:refreshDocItem];

    [viewMenu addItem:[NSMenuItem separatorItem]];

    NSMenuItem *zoomInItem = [[NSMenuItem alloc]
        initWithTitle:@"Zoom In"
        action:action
        keyEquivalent:@"="];
    [zoomInItem setKeyEquivalentModifierMask:NSEventModifierFlagCommand | NSEventModifierFlagShift];
    [zoomInItem setTarget:g_target];
    [zoomInItem setTag:TAG_ZOOM_IN];
    [viewMenu addItem:zoomInItem];

    NSMenuItem *zoomOutItem = [[NSMenuItem alloc]
        initWithTitle:@"Zoom Out"
        action:action
        keyEquivalent:@"-"];
    [zoomOutItem setKeyEquivalentModifierMask:NSEventModifierFlagCommand | NSEventModifierFlagShift];
    [zoomOutItem setTarget:g_target];
    [zoomOutItem setTag:TAG_ZOOM_OUT];
    [viewMenu addItem:zoomOutItem];

    [viewMenu addItem:[NSMenuItem separatorItem]];

    NSMenuItem *closeAllItem = [[NSMenuItem alloc]
        initWithTitle:@"Close All Documents"
        action:action
        keyEquivalent:@"w"];
    [closeAllItem setKeyEquivalentModifierMask:NSEventModifierFlagCommand | NSEventModifierFlagOption];
    [closeAllItem setTarget:g_target];
    [closeAllItem setTag:TAG_CLOSE_ALL];
    [viewMenu addItem:closeAllItem];
    g_close_all_item = closeAllItem;

#import "macos_menu_shortcuts.m"

    NSMenuItem *viewMenuItem = [[NSMenuItem alloc] initWithTitle:@"" action:nil keyEquivalent:@""];
    [viewMenuItem setSubmenu:viewMenu];
