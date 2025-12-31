use std::fs;
use std::path::{Path, PathBuf};

use crate::commons::{detect_avatar_format, extension_hint};
use crate::core::user::identity::UserAvatar;
use crate::core::user::platform::PlatformIdentity;

pub fn current() -> PlatformIdentity {
    let username = whoami::username();
    let display_name = gecos_display_name(&username);
    let domain = domain_from_env();
    // Best-effort: check common Linux user icon locations before giving up.
    let avatar = find_avatar(&username);

    PlatformIdentity {
        display_name,
        username: Some(username),
        domain,
        avatar,
    }
}

fn gecos_display_name(username: &str) -> Option<String> {
    let passwd = fs::read_to_string("/etc/passwd").ok()?;
    for line in passwd.lines() {
        if let Some((name, rest)) = line.split_once(':') {
            if name == username {
                let fields: Vec<&str> = rest.split(':').collect();
                if fields.len() >= 4 {
                    let gecos = fields[3];
                    let name_part = gecos.split(',').next().unwrap_or(gecos).trim();
                    if !name_part.is_empty() {
                        return Some(name_part.to_string());
                    }
                }
            }
        }
    }
    None
}

fn domain_from_env() -> Option<String> {
    for key in ["USERDNSDOMAIN", "USERDOMAIN", "EMAIL", "MAIL"] {
        if let Ok(value) = std::env::var(key) {
            if let Some((_, domain)) = value.split_once('@') {
                return Some(domain.to_string());
            }
        }
    }
    None
}

fn find_avatar(username: &str) -> Option<UserAvatar> {
    let mut candidates = Vec::new();
    if let Some(home) = dirs_next::home_dir() {
        // Common local avatar files used by display managers.
        candidates.push(home.join(".face"));
        candidates.push(home.join(".face.icon"));
    }

    // AccountsService stores per-user icons in a system directory.
    let accounts_icon = Path::new("/var/lib/AccountsService/icons").join(username);
    candidates.push(accounts_icon);

    // AccountsService user file can point to a custom icon path.
    if let Some(icon_path) = accounts_service_icon(username) {
        candidates.push(icon_path);
    }

    for path in candidates {
        if let Some(avatar) = load_avatar(&path) {
            return Some(avatar);
        }
    }

    None
}

fn accounts_service_icon(username: &str) -> Option<PathBuf> {
    let user_path = Path::new("/var/lib/AccountsService/users").join(username);
    let contents = fs::read_to_string(user_path).ok()?;
    for line in contents.lines() {
        if let Some(icon_path) = line.strip_prefix("Icon=") {
            let path = PathBuf::from(icon_path.trim());
            if path.exists() {
                return Some(path);
            }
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
