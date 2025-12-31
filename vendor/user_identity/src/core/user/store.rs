use std::fs;
use std::path::Path;

use crate::commons::{detect_avatar_format, extension_hint};
use crate::core::user::identity::{UserAvatar, UserIdentity};

#[derive(Debug, Clone)]
pub struct UserIdentityStore {
    pub identity: UserIdentity,
}

impl UserIdentityStore {
    pub fn new(identity: UserIdentity) -> Self {
        Self { identity }
    }

    pub fn update_display_name(&mut self, name: String) {
        self.identity.display_name = if name.trim().is_empty() {
            "User".to_string()
        } else {
            name
        };
    }

    pub fn update_avatar(&mut self, avatar: UserAvatar) {
        self.identity.avatar = Some(avatar);
    }

    pub fn clear_avatar(&mut self) {
        self.identity.avatar = None;
    }

    pub fn update_avatar_from_path(&mut self, path: &Path) -> Option<()> {
        let avatar = avatar_from_path(path)?;
        self.update_avatar(avatar);
        Some(())
    }
}

fn avatar_from_path(path: &Path) -> Option<UserAvatar> {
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
