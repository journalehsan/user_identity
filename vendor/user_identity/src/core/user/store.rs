use std::fs;
use std::path::Path;

use crate::commons::{detect_avatar_format, extension_hint};
use crate::core::user::identity::{UserAvatar, UserIdentity};

#[derive(Debug, Clone)]
pub struct UserIdentityStore {
    pub identity: UserIdentity,
    custom_display_name: Option<String>,
    custom_avatar: Option<UserAvatar>,
}

impl UserIdentityStore {
    pub fn new(identity: UserIdentity) -> Self {
        Self {
            identity,
            custom_display_name: None,
            custom_avatar: None,
        }
    }

    pub fn update_display_name(&mut self, name: String) {
        let display = if name.trim().is_empty() {
            "User".to_string()
        } else {
            name
        };
        self.custom_display_name = Some(display.clone());
        self.identity.display_name = display;
    }

    pub fn update_avatar(&mut self, avatar: UserAvatar) {
        self.custom_avatar = Some(avatar.clone());
        self.identity.avatar = Some(avatar);
    }

    pub fn clear_avatar(&mut self) {
        self.custom_avatar = None;
        self.identity.avatar = None;
    }

    pub fn update_avatar_from_path(&mut self, path: &Path) -> Option<()> {
        let avatar = avatar_from_path(path)?;
        self.update_avatar(avatar);
        Some(())
    }

    pub fn refresh_from_current(&mut self, identity: UserIdentity) {
        self.identity = identity;
        if let Some(name) = self.custom_display_name.clone() {
            self.identity.display_name = name;
        }
        if let Some(avatar) = self.custom_avatar.clone() {
            self.identity.avatar = Some(avatar);
        }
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
