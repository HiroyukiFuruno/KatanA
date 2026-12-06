pub(super) fn search(home_dir: &str) -> Vec<String> {
    #[cfg(target_os = "macos")]
    {
        macos(home_dir)
    }

    #[cfg(target_os = "windows")]
    {
        windows(home_dir)
    }

    #[cfg(target_os = "linux")]
    {
        linux(home_dir)
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Vec::new()
    }
}

#[cfg(target_os = "macos")]
fn macos(home_dir: &str) -> Vec<String> {
    let mut dirs = vec![
        "/System/Library/Fonts".to_string(),
        "/System/Library/Fonts/Supplemental".to_string(),
        "/Library/Fonts".to_string(),
    ];
    if !home_dir.is_empty() {
        dirs.push(format!("{home_dir}/Library/Fonts"));
    }
    dirs
}

#[cfg(target_os = "windows")]
fn windows(home_dir: &str) -> Vec<String> {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let mut dirs = vec![format!("{windir}\\Fonts")];
    let local_app_data =
        std::env::var("LOCALAPPDATA").unwrap_or_else(|_| format!("{home_dir}\\AppData\\Local"));
    if !home_dir.is_empty() {
        dirs.push(format!("{local_app_data}\\Microsoft\\Windows\\Fonts"));
    }
    dirs
}

#[cfg(target_os = "linux")]
fn linux(home_dir: &str) -> Vec<String> {
    let mut dirs = vec![
        "/usr/share/fonts".to_string(),
        "/usr/local/share/fonts".to_string(),
    ];
    if !home_dir.is_empty() {
        dirs.push(format!("{home_dir}/.local/share/fonts"));
        dirs.push(format!("{home_dir}/.fonts"));
    }
    dirs
}
