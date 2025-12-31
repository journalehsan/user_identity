use crate::core::user::platform;

#[derive(Debug, Clone)]
pub struct UserIdentity {
    pub display_name: String,
    pub username: String,
    pub handle: String,
    pub avatar: Option<UserAvatar>,
}

#[derive(Debug, Clone)]
pub enum UserAvatar {
    Png(Vec<u8>),
    Jpeg(Vec<u8>),
    Bmp(Vec<u8>),
    Svg(String),
}

impl UserIdentity {
    pub fn current() -> Self {
        Self::current_with_fallback("User")
    }

    pub fn current_with_fallback(display_name_fallback: &str) -> Self {
        let platform = platform::current();
        let username = platform
            .username
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| whoami::username());

        let realname = whoami::realname();
        let realname = if realname.trim().is_empty() {
            None
        } else {
            Some(realname)
        };

        let display_name = platform
            .display_name
            .filter(|s| !s.trim().is_empty())
            .or(realname)
            .unwrap_or_else(|| {
                capitalize_first(&username).unwrap_or_else(|| display_name_fallback.to_string())
            });

        let handle = build_handle(&username, platform.domain.as_deref());

        Self {
            display_name,
            username,
            handle,
            avatar: platform.avatar,
        }
    }
}

fn build_handle(username: &str, domain: Option<&str>) -> String {
    if username.contains('@') {
        return username.to_string();
    }
    if let Some(domain) = domain {
        if !domain.trim().is_empty() {
            return format!("{}@{}", username, domain);
        }
    }
    format!("@{}", username)
}

fn capitalize_first(value: &str) -> Option<String> {
    let mut chars = value.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().collect::<String>() + chars.as_str())
}
