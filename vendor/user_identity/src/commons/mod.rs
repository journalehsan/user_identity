pub const DEFAULT_AVATAR_SVG: &str = r##"
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <circle cx="64" cy="64" r="64" fill="#E5E7EB"/>
  <circle cx="64" cy="50" r="20" fill="#9CA3AF"/>
  <path d="M32 112c0-17.7 14.3-32 32-32s32 14.3 32 32" fill="#9CA3AF"/>
</svg>
"##;

pub fn detect_avatar_format(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 4 && bytes[0..4] == [0x89, 0x50, 0x4E, 0x47] {
        return Some("png");
    }
    if bytes.len() >= 2 && bytes[0..2] == [0xFF, 0xD8] {
        return Some("jpeg");
    }
    if bytes.len() >= 2 && bytes[0..2] == [0x42, 0x4D] {
        return Some("bmp");
    }
    let lower = std::str::from_utf8(bytes).ok()?.to_ascii_lowercase();
    if lower.contains("<svg") {
        return Some("svg");
    }
    None
}

pub fn extension_hint(path: &std::path::Path) -> Option<&'static str> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some("png"),
        "jpg" | "jpeg" => Some("jpeg"),
        "bmp" => Some("bmp"),
        "svg" => Some("svg"),
        _ => None,
    }
}
