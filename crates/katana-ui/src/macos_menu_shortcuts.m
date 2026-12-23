    /* WHY: Also alias Cmd+P to command palette for parity with VS Code */
    /* WHY: We use the same TAG and a different key equivalent. */
    /* WHY: To avoid duplication in the menu while supporting multiple shortcuts, */
    /* WHY: we can add it as a hidden item or just rely on the shell_ui.rs handling for Cmd+P. */
    /* WHY: However, to show it in the menu without a separate visible entry, */
    /* WHY: we use a hidden menu item or just skip it if we want it clean. */
    /* WHY: Let's add it as an 'alternate' to the same menu item if possible, */
    /* WHY: but Cocoa NSMenuItem doesn't easily support two shortcuts for one item. */
    /* WHY: A common trick is to add another item with the same action/tag but make it hidden. */
    NSMenuItem *paletteItem2 = [[NSMenuItem alloc]
        initWithTitle:@"Command Palette…"
        action:action
        keyEquivalent:@"p"];
    [paletteItem2 setTarget:g_target];
    [paletteItem2 setTag:TAG_COMMAND_PALETTE];
    [paletteItem2 setHidden:YES]; /* WHY: Hide from view but keep shortcut active */
    [viewMenu addItem:paletteItem2];

    /* WHY: Image-only Cmd+V is swallowed before egui emits a paste event. */
    /* WHY: Keep this hidden shortcut disabled unless the editor is focused and */
    /* WHY: the native pasteboard currently contains an image. */
    NSMenuItem *pasteClipboardImageItem = [[NSMenuItem alloc]
        initWithTitle:@"Paste Image from Clipboard"
        action:action
        keyEquivalent:@""];
    [pasteClipboardImageItem setTarget:g_target];
    [pasteClipboardImageItem setTag:TAG_PASTE_CLIPBOARD_IMAGE];
    [pasteClipboardImageItem setHidden:YES];
    [pasteClipboardImageItem setEnabled:NO];
    [pasteClipboardImageItem setKeyEquivalentModifierMask:NSEventModifierFlagCommand];
    [viewMenu addItem:pasteClipboardImageItem];
    g_paste_clipboard_image_item = pasteClipboardImageItem;

    g_command_palette_item = paletteItem;
