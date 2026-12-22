static NSArray<NSPasteboardType> *katana_supported_pasteboard_image_types(void) {
    return @[
        NSPasteboardTypePNG,
        NSPasteboardTypeTIFF,
        @"public.png",
        @"public.jpeg",
        @"public.tiff",
        @"public.heic",
        @"public.heif",
        @"com.compuserve.gif",
        @"org.webmproject.webp",
        @"Apple PNG pasteboard type",
        @"Apple TIFF pasteboard type",
        @"NeXT TIFF v4.0 pasteboard type",
    ];
}

static NSData *katana_png_data_from_image(NSImage *image) {
    if (image == nil) {
        return nil;
    }

    CGImageRef cgImage = [image CGImageForProposedRect:NULL context:nil hints:nil];
    if (cgImage == NULL) {
        return nil;
    }

    NSBitmapImageRep *bitmap = [[NSBitmapImageRep alloc] initWithCGImage:cgImage];
    return [bitmap representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
}

static NSData *katana_png_data_from_image_data(NSData *data) {
    if (data == nil || [data length] == 0) {
        return nil;
    }

    NSImage *image = [[NSImage alloc] initWithData:data];
    return katana_png_data_from_image(image);
}

static NSData *katana_png_data_from_pasteboard(void) {
    NSPasteboard *pasteboard = [NSPasteboard generalPasteboard];
    NSData *pngData = [pasteboard dataForType:NSPasteboardTypePNG];
    if (pngData != nil && [pngData length] > 0) {
        return pngData;
    }

    for (NSPasteboardType type in katana_supported_pasteboard_image_types()) {
        NSData *data = [pasteboard dataForType:type];
        NSData *converted = katana_png_data_from_image_data(data);
        if (converted != nil && [converted length] > 0) {
            return converted;
        }
    }

    NSImage *image = [[NSImage alloc] initWithPasteboard:pasteboard];
    return katana_png_data_from_image(image);
}

static BOOL katana_pasteboard_has_image(void) {
    NSPasteboard *pasteboard = [NSPasteboard generalPasteboard];
    NSInteger changeCount = [pasteboard changeCount];
    if (changeCount != g_pasteboard_image_change_count) {
        NSData *pngData = katana_png_data_from_pasteboard();
        g_pasteboard_image_available = (pngData != nil && [pngData length] > 0) ? YES : NO;
        g_pasteboard_image_change_count = changeCount;
    }
    return g_pasteboard_image_available;
}

static BOOL katana_should_intercept_clipboard_image_paste(
    BOOL editorFocused,
    BOOL imageAvailable,
    NSEventModifierFlags modifierFlags,
    NSString *characters
) {
    if (!editorFocused || !imageAvailable || characters == nil) {
        return NO;
    }

    NSEventModifierFlags commandFamily =
        NSEventModifierFlagCommand |
        NSEventModifierFlagShift |
        NSEventModifierFlagOption |
        NSEventModifierFlagControl |
        NSEventModifierFlagFunction;
    NSEventModifierFlags activeCommandFamily = modifierFlags & commandFamily;
    if (activeCommandFamily != NSEventModifierFlagCommand) {
        return NO;
    }

    return [[characters lowercaseString] isEqualToString:@"v"];
}

bool katana_should_intercept_clipboard_image_paste_for_test(
    bool editor_focused,
    bool image_available,
    unsigned long modifier_flags,
    const char *characters
) {
    @autoreleasepool {
        NSString *charactersString = nil;
        if (characters != NULL) {
            charactersString = [NSString stringWithUTF8String:characters];
        }
        return katana_should_intercept_clipboard_image_paste(
            editor_focused ? YES : NO,
            image_available ? YES : NO,
            (NSEventModifierFlags)modifier_flags,
            charactersString
        );
    }
}

int katana_clipboard_image_paste_action_for_test(
    bool editor_focused,
    bool image_available,
    unsigned long modifier_flags,
    const char *characters
) {
    return katana_should_intercept_clipboard_image_paste_for_test(
        editor_focused,
        image_available,
        modifier_flags,
        characters
    ) ? TAG_PASTE_CLIPBOARD_IMAGE : 0;
}

static BOOL katana_should_intercept_clipboard_image_paste_event(NSEvent *event) {
    if ([event type] != NSEventTypeKeyDown) {
        return NO;
    }

    return katana_should_intercept_clipboard_image_paste(
        g_editor_focused_for_image_paste,
        katana_pasteboard_has_image(),
        [event modifierFlags],
        [event charactersIgnoringModifiers]
    );
}

static void katana_install_clipboard_image_paste_monitor(void) {
    if (g_clipboard_image_paste_monitor != nil) {
        return;
    }

    g_clipboard_image_paste_monitor = [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskKeyDown handler:^NSEvent *(NSEvent *event) {
        if (katana_should_intercept_clipboard_image_paste_event(event)) {
            g_last_action = TAG_PASTE_CLIPBOARD_IMAGE;
            return nil;
        }
        return event;
    }];
}

bool katana_read_clipboard_image_png(unsigned char **out_bytes, unsigned long *out_len) {
    @autoreleasepool {
        if (out_bytes == NULL || out_len == NULL) {
            return false;
        }

        *out_bytes = NULL;
        *out_len = 0;

        NSData *pngData = katana_png_data_from_pasteboard();
        if (pngData == nil || [pngData length] == 0) {
            return false;
        }

        unsigned long length = (unsigned long)[pngData length];
        unsigned char *buffer = malloc(length);
        if (buffer == NULL) {
            return false;
        }

        memcpy(buffer, [pngData bytes], length);
        *out_bytes = buffer;
        *out_len = length;
        return true;
    }
}

void katana_free_clipboard_image(unsigned char *bytes) {
    free(bytes);
}
