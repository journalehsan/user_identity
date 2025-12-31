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
    for key in ["EMAIL", "MAIL"] {
        if let Ok(value) = std::env::var(key) {
            if let Some((_, domain)) = value.split_once('@') {
                return Some(domain.to_string());
            }
        }
    }
    None
}

fn find_avatar() -> Option<UserAvatar> {
    let mut candidates = Vec::new();
    if let Some(home) = dirs_next::home_dir() {
        // macOS does not expose a stable user picture path without APIs; try common local files.
        candidates.push(home.join(".face"));
        candidates.push(home.join(".face.icon"));
        candidates.push(home.join("Library/Images/AccountPicture.png"));
        candidates.push(home.join("Library/Images/AccountPicture.jpg"));
    }

    for path in candidates {
        if let Some(avatar) = load_avatar(&path) {
            return Some(avatar);
        }
    }

    None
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
