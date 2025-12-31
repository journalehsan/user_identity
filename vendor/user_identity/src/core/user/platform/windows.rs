use std::fs;
use std::path::{Path, PathBuf};

use crate::commons::{detect_avatar_format, extension_hint};
use crate::core::user::identity::UserAvatar;
use crate::core::user::platform::PlatformIdentity;

pub fn current() -> PlatformIdentity {
    let username = whoami::username();
    let display_name = whoami::realname();
    let display_name = if display_name.trim().is_empty() {
        None
    } else {
        Some(display_name)
    };

    let domain = domain_from_env();
    let avatar = find_avatar();

    PlatformIdentity {
        display_name,
        username: Some(username),
        domain,
        avatar,
    }
}

fn domain_from_env() -> Option<String> {
    for key in ["USERDNSDOMAIN", "USERDOMAIN"] {
        if let Ok(value) = std::env::var(key) {
            if !value.trim().is_empty() {
                return Some(value);
            }
        }
    }
    None
}

fn find_avatar() -> Option<UserAvatar> {
    let mut roots = Vec::new();
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        // Windows stores account pictures under the user's Local AppData.
        roots.push(PathBuf::from(local_app).join("Microsoft\\Windows\\AccountPictures"));
    }
    if let Ok(app_data) = std::env::var("APPDATA") {
        // Fallback to Roaming AppData if Local is missing.
        roots.push(PathBuf::from(app_data).join("Microsoft\\Windows\\AccountPictures"));
    }

    for root in roots {
        if let Some(avatar) = newest_avatar_in_dir(&root) {
            return Some(avatar);
        }
    }

    None
}

fn newest_avatar_in_dir(path: &Path) -> Option<UserAvatar> {
    let entries = fs::read_dir(path).ok()?;
    let mut newest: Option<(std::time::SystemTime, PathBuf)> = None;

    for entry in entries.flatten() {
        let path = entry.path();
        if !is_supported_extension(&path) {
            continue;
        }
        let metadata = entry.metadata().ok()?;
        let modified = metadata.modified().ok()?;
        match newest {
            Some((current_time, _)) if modified <= current_time => {}
            _ => newest = Some((modified, path)),
        }
    }

    let path = newest?.1;
    load_avatar(&path)
}

fn is_supported_extension(path: &Path) -> bool {
    matches!(
        extension_hint(path),
        Some("png") | Some("jpeg") | Some("bmp") | Some("svg")
    )
}

fn load_avatar(path: &Path) -> Option<UserAvatar> {
    let bytes = fs::read(path).ok()?;
    let format = extension_hint(path).or_else(|| detect_avatar_format(&bytes));
    match format? {
        "png" => Some(UserAvatar::Png(bytes)),
        "jpeg" => Some(UserAvatar::Jpeg(bytes)),
        "bmp" => Some(UserAvatar::Bmp(bytes)),
        "svg" => String::from_utf8(bytes).ok().map(UserAvatar::Svg),
        _ => None,
    }
}
