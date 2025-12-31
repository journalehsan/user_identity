use crate::core::user::identity::UserAvatar;

pub struct PlatformIdentity {
    pub display_name: Option<String>,
    pub username: Option<String>,
    pub domain: Option<String>,
    pub avatar: Option<UserAvatar>,
}

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "windows")]
pub fn current() -> PlatformIdentity {
    windows::current()
}

#[cfg(target_os = "linux")]
pub fn current() -> PlatformIdentity {
    linux::current()
}

#[cfg(target_os = "macos")]
pub fn current() -> PlatformIdentity {
    macos::current()
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub fn current() -> PlatformIdentity {
    PlatformIdentity {
        display_name: None,
        username: Some(whoami::username()),
        domain: None,
        avatar: None,
    }
}
