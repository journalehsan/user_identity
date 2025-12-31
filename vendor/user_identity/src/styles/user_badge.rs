use iced::{widget::container, Border, Color};

#[derive(Debug, Clone)]
pub struct UserBadgeStyle {
    pub avatar_size: u16,
    pub avatar_border_width: f32,
    pub spacing: u16,
    pub name_text_size: u16,
    pub handle_text_size: u16,
    pub icon_size: u16,
    pub handle_color: Color,
    pub accent_color: Color,
    pub card_background: Color,
    pub padding: u16,
    pub border_radius: f32,
}

impl Default for UserBadgeStyle {
    fn default() -> Self {
        Self {
            avatar_size: 56,
            avatar_border_width: 2.0,
            spacing: 16,
            name_text_size: 20,
            handle_text_size: 14,
            icon_size: 20,
            handle_color: Color::from_rgb(0.38, 0.42, 0.47),
            accent_color: Color::from_rgb(1.0, 0.8, 0.0),
            card_background: Color::from_rgb(0.96, 0.97, 0.98),
            padding: 16,
            border_radius: 16.0,
        }
    }
}

impl UserBadgeStyle {
    pub fn container_appearance(&self) -> container::Appearance {
        container::Appearance {
            background: Some(self.card_background.into()),
            border: Border::with_radius(self.border_radius),
            ..container::Appearance::default()
        }
    }
}
