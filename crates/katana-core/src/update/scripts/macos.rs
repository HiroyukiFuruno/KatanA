use std::path::Path;

const MACOS_SCRIPT_TEMPLATE: &str = r#"#!/bin/bash
set -e
sleep 1
TARGET_BAK=\"{target}.bak\"
rm -rf \"$TARGET_BAK\"

if [ -d \"{target}\" ]; then
    echo \"Backing up existing installation...\"
    mv \"{target}\" \"$TARGET_BAK\"
fi

if ! mv \"{extracted}\" \"{target}\"; then
    echo \"Swap failed! Rolling back...\"
    osascript -e 'display alert \"Update Failed\" message \"Could not complete the application update. The original version has been restored.\" as critical' || true
    rm -rf \"{target}\"

    if [ -d \"$TARGET_BAK\" ]; then
        mv \"$TARGET_BAK\" \"{target}\"
    fi

    open \"{target}\" || true
    rm -rf \"{temp_dir}\"
    exit 1
fi

xattr -cr \"{target}\" || true
open \"{target}\"
rm -rf \"$TARGET_BAK\"
rm -rf \"{temp_dir}\"
"#;

pub(super) fn generate_script_content(target: &Path, extracted: &Path, temp: &Path) -> String {
    super::render_script(
        MACOS_SCRIPT_TEMPLATE,
        &[
            ("{target}", target.display().to_string()),
            ("{extracted}", extracted.display().to_string()),
            ("{temp_dir}", temp.display().to_string()),
        ],
    )
}
