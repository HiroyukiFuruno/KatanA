#import <Cocoa/Cocoa.h>
#import <stdbool.h>
#import <stdlib.h>
#import <string.h>

/* WHY: Tag constants for identifying menu actions. */
/* WHY: Should match the MenuAction enum in Rust. */
enum {
    TAG_OPEN_WORKSPACE = 1,
    TAG_SAVE           = 2,
    TAG_OPEN_FILE      = 21,
    TAG_LANG_AUTO      = 38,
    TAG_LANG_EN        = 3,
    TAG_LANG_JA        = 4,
    TAG_ABOUT          = 5,
    TAG_SETTINGS       = 6,
    TAG_LANG_ZH_CN     = 7,
    TAG_LANG_ZH_TW     = 8,
    TAG_LANG_KO        = 9,
    TAG_LANG_PT        = 10,
    TAG_LANG_FR        = 11,
    TAG_LANG_DE        = 12,
    TAG_LANG_ES        = 13,
    TAG_LANG_IT        = 14,
    TAG_CHECK_UPDATES  = 15,
    TAG_RELEASE_NOTES  = 16,
    TAG_COMMAND_PALETTE = 17,
    TAG_DEMO           = 18,
    TAG_WELCOME_SCREEN = 19,
    TAG_USER_GUIDE      = 20,
    TAG_CLOSE_WORKSPACE = 23,
    TAG_EXPLORER       = 24,
    TAG_REFRESH_EXPLORER = 25,
    TAG_CLOSE_ALL      = 26,
    TAG_GITHUB         = 27,
    TAG_REFRESH_DOCUMENT = 34,
    TAG_ZOOM_IN        = 35,
    TAG_ZOOM_OUT       = 36,
    TAG_PASTE_CLIPBOARD_IMAGE = 37,
};

/* WHY: Global: Tag of the last selected menu action. */
/* WHY: Read by polling from Rust. */
static volatile int g_last_action = 0;

@interface KatanaMenuTarget : NSObject
- (void)menuAction:(id)sender;
@end

@implementation KatanaMenuTarget
- (void)menuAction:(id)sender {
    NSMenuItem *item = (NSMenuItem *)sender;
    g_last_action = (int)[item tag];
}
@end

static KatanaMenuTarget *g_target = nil;

static NSMenu *g_file_menu = nil;
static NSMenuItem *g_open_workspace_item = nil;
static NSMenuItem *g_open_file_item = nil;
static NSMenuItem *g_close_workspace_item = nil;
static NSMenuItem *g_save_item = nil;
static NSMenu *g_view_menu = nil;
static NSMenuItem *g_command_palette_item = nil;
static NSMenuItem *g_explorer_item = nil;
static NSMenuItem *g_refresh_explorer_item = nil;
static NSMenuItem *g_close_all_item = nil;
static NSMenu *g_settings_menu = nil;
static NSMenuItem *g_preferences_item = nil;
static NSMenu *g_language_menu = nil;
static NSMenuItem *g_about_item = nil;
static NSMenuItem *g_check_updates_item = nil;
static NSMenuItem *g_quit_item = nil;
static NSMenu *g_help_menu = nil;
static NSMenuItem *g_release_notes_item = nil;
static NSMenuItem *g_welcome_item = nil;
static NSMenuItem *g_guide_item = nil;
static NSMenuItem *g_demo_item = nil;
static NSMenuItem *g_github_item = nil;
static NSMenuItem *g_paste_clipboard_image_item = nil;
static NSInteger g_pasteboard_image_change_count = -1;
static BOOL g_pasteboard_image_available = NO;
static BOOL g_editor_focused_for_image_paste = NO;
static id g_clipboard_image_paste_monitor = nil;
