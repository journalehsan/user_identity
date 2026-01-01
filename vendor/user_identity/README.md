# User Identity

A cross-platform Rust library for retrieving user identity information including display name, username, and user avatar.

## Features

- **Cross-platform support**: Works on Windows, Linux, and macOS
- **Display name detection**: Automatically retrieves the user's real name from system settings
- **Username resolution**: Gets the system username with fallbacks
- **User avatar support**: Detects and loads user avatars from common system locations
- **Handle generation**: Creates user handles in format `@username` or `username@domain`
- **Iced integration**: Includes pre-built widgets for Iced GUI applications

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
user_identity = "0.1.0"
```

From GitHub (latest main):

```toml
[dependencies]
user_identity = { git = "https://github.com/journalehsan/user_identity.git" }
iced = "0.12.1"
```

## Basic Usage

```rust
use user_identity::core::user::identity::UserIdentity;

fn main() {
    // Get current user identity with default fallback
    let user = UserIdentity::current();
    
    println!("Display name: {}", user.display_name);
    println!("Username: {}", user.username);
    println!("Handle: {}", user.handle);
    
    // Check if user has an avatar
    if let Some(avatar) = &user.avatar {
        match avatar {
            UserAvatar::Png(data) => {
                // Handle PNG avatar data
            }
            UserAvatar::Jpeg(data) => {
                // Handle JPEG avatar data
            }
            UserAvatar::Svg(svg_content) => {
                // Handle SVG avatar
            }
            // ... other formats
        }
    }
}
```

## Custom Fallback

Provide a custom fallback display name when the system doesn't have one set:

```rust
let user = UserIdentity::current_with_fallback("Anonymous User");
```

## Platform-Specific Details

### Linux
- Reads display name from `/etc/passwd` GECOS field
- Looks for avatars in common locations:
  - `~/.face` and `~/.face.icon`
  - `/var/lib/AccountsService/icons/username`
  - AccountsService configuration files

### Windows
- Retrieves display name from Windows user profile
- Supports Windows-specific avatar locations

### macOS
- Uses macOS system APIs for user information
- Follows macOS conventions for user data

## Iced Integration

The library includes ready-to-use widgets for Iced applications:

### User Badge Widget

```rust
use user_identity::styles::UserBadgeStyle;
use user_identity::widgets::user_badge;
use user_identity::core::user::UserIdentity;
use iced::{Element, Theme};

#[derive(Debug, Clone)]
pub enum Message {
    PickAvatar,
    EditName,
    NameChanged(String),
    SaveName,
}

fn view(identity: UserIdentity, editing: bool, edit_value: String) -> Element<'static, Message> {
    user_badge(identity)
        .style(UserBadgeStyle::default())
        .editing(editing, edit_value)
        .on_avatar_click(Message::PickAvatar)
        .on_edit_click(Message::EditName)
        .on_name_input(Message::NameChanged)
        .on_save_click(Message::SaveName)
        .view()
}
```

### Styling

Customize the appearance of user badges:

```rust
use user_identity::styles::UserBadgeStyle;

let style = UserBadgeStyle {
    accent_color: iced::Color::from_rgb(1.0, 0.8, 0.0),
    avatar_border_width: 2.0,
    ..UserBadgeStyle::default()
};
```

## API Reference

### UserIdentity

The main struct containing user identity information:

```rust
pub struct UserIdentity {
    pub display_name: String,  // User's real name
    pub username: String,      // System username
    pub handle: String,        // Generated handle
    pub avatar: Option<UserAvatar>, // User avatar if available
}
```

### UserAvatar

Represents different avatar formats:

```rust
pub enum UserAvatar {
    Png(Vec<u8>),    // PNG image data
    Jpeg(Vec<u8>),   // JPEG image data  
    Bmp(Vec<u8>),    // BMP image data
    Svg(String),     // SVG content as string
}
```

## Examples

See the `examples/` directory for complete working examples:

- Basic usage example
- Iced application integration
- Custom styling examples

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Issues

If you encounter any bugs or have feature requests, please report them on the [GitHub issues page](https://github.com/journalehsan/user_identity/issues).
