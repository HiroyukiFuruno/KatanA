pub struct MetaInfoLogic;

impl MetaInfoLogic {
    /* WHY: Human-readable size: bytes / KB / MB / GB */
    pub fn format_file_size(bytes: u64) -> String {
        const KB: u64 = 1_024;
        const MB: u64 = KB * 1_024;
        const GB: u64 = MB * 1_024;
        match bytes {
            b if b >= GB => format!("{:.2} GB ({} bytes)", b as f64 / GB as f64, b),
            b if b >= MB => format!("{:.2} MB ({} bytes)", b as f64 / MB as f64, b),
            b if b >= KB => format!("{:.1} KB ({} bytes)", b as f64 / KB as f64, b),
            b => format!("{} bytes", b),
        }
    }

    /* WHY: Format SystemTime as local datetime string. */
    pub fn format_system_time(t: std::time::SystemTime) -> String {
        jiff::ZonedDateTime::try_from(t)
            .expect("valid system time")
            .strftime("%Y-%m-%d  %H:%M:%S")
            .to_string()
    }

    #[cfg(unix)]
    pub fn resolve_unix_owner(uid: u32) -> String {
        use nix::unistd::{Uid, User};

        match User::from_uid(Uid::from_raw(uid)) {
            Ok(Some(user)) => Self::owner_label(uid, &user.name),
            Ok(None) | Err(_) => uid.to_string(),
        }
    }

    #[cfg(unix)]
    fn owner_label(uid: u32, name: &str) -> String {
        /* WHY: nix が欠損や復号エラーを空文字や置換文字に変えた場合も、所有者は UID で示す。 */
        if name.is_empty() || name.contains(char::REPLACEMENT_CHARACTER) {
            uid.to_string()
        } else {
            format!("{name} ({uid})")
        }
    }

    #[cfg(unix)]
    /* WHY: Format Unix file mode as "drwxr-xr-x" style string. */
    pub fn format_unix_permissions(mode: u32) -> String {
        /* WHY: Unix mode masks and bits for permission formatting. */
        const UNIX_MODE_MASK: u32 = 0o170000;
        const UNIX_MODE_DIR: u32 = 0o040000;
        const UNIX_MODE_LINK: u32 = 0o120000;
        const MODE_BITS: [(u32, char); 9] = [
            (0o400, 'r'),
            (0o200, 'w'),
            (0o100, 'x'),
            (0o040, 'r'),
            (0o020, 'w'),
            (0o010, 'x'),
            (0o004, 'r'),
            (0o002, 'w'),
            (0o001, 'x'),
        ];

        let file_type = match mode & UNIX_MODE_MASK {
            UNIX_MODE_DIR => 'd',
            UNIX_MODE_LINK => 'l',
            _ => '-',
        };
        let perm: String = MODE_BITS
            .iter()
            .map(|&(bit, c)| if mode & bit != 0 { c } else { '-' })
            .collect();
        format!("{}{}", file_type, perm)
    }
}

#[cfg(all(unix, test))]
mod tests {
    use super::MetaInfoLogic;

    #[test]
    fn unix_owner_matches_system_account() {
        let output = std::process::Command::new("id")
            .args(["-un", "0"])
            .output()
            .expect("run id");
        assert!(output.status.success());
        let name = std::str::from_utf8(&output.stdout).expect("account name");
        assert_eq!(
            MetaInfoLogic::resolve_unix_owner(0),
            format!("{} (0)", name.trim_end())
        );
    }

    #[test]
    fn unix_owner_uses_uid_when_the_name_is_unreliable() {
        for name in ["", "user\u{fffd}"] {
            assert_eq!(MetaInfoLogic::owner_label(123, name), "123");
        }
    }
}
