    /* WHY: --- Settings > Language --- */
    NSMenu *langMenu = [[NSMenu alloc] initWithTitle:@"Language"];
    g_language_menu = langMenu;

    NSMenuItem *autoItem = [[NSMenuItem alloc]
        initWithTitle:@"Auto"
        action:action
        keyEquivalent:@""];
    [autoItem setTarget:g_target];
    [autoItem setTag:TAG_LANG_AUTO];
    [langMenu addItem:autoItem];

    NSMenuItem *enItem = [[NSMenuItem alloc]
        initWithTitle:@"English"
        action:action
        keyEquivalent:@""];
    [enItem setTarget:g_target];
    [enItem setTag:TAG_LANG_EN];
    [langMenu addItem:enItem];

    NSMenuItem *jaItem = [[NSMenuItem alloc]
        initWithTitle:@"日本語"
        action:action
        keyEquivalent:@""];
    [jaItem setTarget:g_target];
    [jaItem setTag:TAG_LANG_JA];
    [langMenu addItem:jaItem];

    NSMenuItem *zhCNItem = [[NSMenuItem alloc] initWithTitle:@"简体中文" action:action keyEquivalent:@""];
    [zhCNItem setTarget:g_target];
    [zhCNItem setTag:TAG_LANG_ZH_CN];
    [langMenu addItem:zhCNItem];

    NSMenuItem *zhTWItem = [[NSMenuItem alloc] initWithTitle:@"繁體中文" action:action keyEquivalent:@""];
    [zhTWItem setTarget:g_target];
    [zhTWItem setTag:TAG_LANG_ZH_TW];
    [langMenu addItem:zhTWItem];

    NSMenuItem *koItem = [[NSMenuItem alloc] initWithTitle:@"한국어" action:action keyEquivalent:@""];
    [koItem setTarget:g_target];
    [koItem setTag:TAG_LANG_KO];
    [langMenu addItem:koItem];

    NSMenuItem *ptItem = [[NSMenuItem alloc] initWithTitle:@"Português" action:action keyEquivalent:@""];
    [ptItem setTarget:g_target];
    [ptItem setTag:TAG_LANG_PT];
    [langMenu addItem:ptItem];

    NSMenuItem *frItem = [[NSMenuItem alloc] initWithTitle:@"Français" action:action keyEquivalent:@""];
    [frItem setTarget:g_target];
    [frItem setTag:TAG_LANG_FR];
    [langMenu addItem:frItem];

    NSMenuItem *deItem = [[NSMenuItem alloc] initWithTitle:@"Deutsch" action:action keyEquivalent:@""];
    [deItem setTarget:g_target];
    [deItem setTag:TAG_LANG_DE];
    [langMenu addItem:deItem];

    NSMenuItem *esItem = [[NSMenuItem alloc] initWithTitle:@"Español" action:action keyEquivalent:@""];
    [esItem setTarget:g_target];
    [esItem setTag:TAG_LANG_ES];
    [langMenu addItem:esItem];

    NSMenuItem *itItem = [[NSMenuItem alloc] initWithTitle:@"Italiano" action:action keyEquivalent:@""];
    [itItem setTarget:g_target];
    [itItem setTag:TAG_LANG_IT];
    [langMenu addItem:itItem];

    NSMenuItem *langMenuItem = [[NSMenuItem alloc] initWithTitle:@"Language" action:nil keyEquivalent:@""];
    [langMenuItem setSubmenu:langMenu];

    NSMenu *settingsMenu = [[NSMenu alloc] initWithTitle:@"Settings"];
    g_settings_menu = settingsMenu;

    NSMenuItem *prefsItem = [[NSMenuItem alloc]
        initWithTitle:@"Preferences…"
        action:action
        keyEquivalent:@","];
    [prefsItem setTarget:g_target];
    [prefsItem setTag:TAG_SETTINGS];
    [settingsMenu addItem:prefsItem];
    g_preferences_item = prefsItem;

    [settingsMenu addItem:[NSMenuItem separatorItem]];
    [settingsMenu addItem:langMenuItem];

    NSMenuItem *settingsMenuItem = [[NSMenuItem alloc] initWithTitle:@"" action:nil keyEquivalent:@""];
    [settingsMenuItem setSubmenu:settingsMenu];

    /* WHY: --- Help Menu --- */
    NSMenu *helpMenu = [[NSMenu alloc] initWithTitle:@"Help"];
    g_help_menu = helpMenu;

    NSMenuItem *releaseNotesItem = [[NSMenuItem alloc]
        initWithTitle:@"Release Notes"
        action:action
        keyEquivalent:@""];
    [releaseNotesItem setTarget:g_target];
    [releaseNotesItem setTag:TAG_RELEASE_NOTES];
    [helpMenu addItem:releaseNotesItem];
    g_release_notes_item = releaseNotesItem;

    [helpMenu addItem:[NSMenuItem separatorItem]];

    NSMenuItem *welcomeItem = [[NSMenuItem alloc]
        initWithTitle:@"Welcome Screen"
        action:action
        keyEquivalent:@""];
    [welcomeItem setTarget:g_target];
    [welcomeItem setTag:TAG_WELCOME_SCREEN];
    [helpMenu addItem:welcomeItem];
    g_welcome_item = welcomeItem;

    NSMenuItem *guideItem = [[NSMenuItem alloc]
        initWithTitle:@"User Guide"
        action:action
        keyEquivalent:@""];
    [guideItem setTarget:g_target];
    [guideItem setTag:TAG_USER_GUIDE];
    [helpMenu addItem:guideItem];
    g_guide_item = guideItem;

    NSMenuItem *demoItem = [[NSMenuItem alloc]
        initWithTitle:@"Demo"
        action:action
        keyEquivalent:@"d"];
    [demoItem setKeyEquivalentModifierMask:NSEventModifierFlagCommand | NSEventModifierFlagOption];
    [demoItem setTarget:g_target];
    [demoItem setTag:TAG_DEMO];
    [helpMenu addItem:demoItem];
    g_demo_item = demoItem;

    [helpMenu addItem:[NSMenuItem separatorItem]];

    NSMenuItem *githubItem = [[NSMenuItem alloc]
        initWithTitle:@"GitHub Repository"
        action:action
        keyEquivalent:@""];
    [githubItem setTarget:g_target];
    [githubItem setTag:TAG_GITHUB];
    [helpMenu addItem:githubItem];
    g_github_item = githubItem;

    NSMenuItem *helpMenuItem = [[NSMenuItem alloc] initWithTitle:@"Help" action:nil keyEquivalent:@""];
    [helpMenuItem setSubmenu:helpMenu];

    /* WHY: --- Build Main Menu --- */
    NSMenu *mainMenu = [[NSMenu alloc] initWithTitle:@""];
    [NSApp setMainMenu:mainMenu];
    [mainMenu addItem:appMenuItem];
    [mainMenu addItem:fileMenuItem];
    [mainMenu addItem:viewMenuItem];
    [mainMenu addItem:settingsMenuItem];
    [mainMenu addItem:helpMenuItem];

    /* WHY: Prevent macOS from auto-injecting the Spotlight Search box into our custom "Help" menu */
    /* WHY: by explicitly giving it a dummy, detached Help Menu. */
    NSMenu *dummyHelpMenu = [[NSMenu alloc] initWithTitle:@"DummyHelp"];
    [NSApp setHelpMenu:dummyHelpMenu];
}
