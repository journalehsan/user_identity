use iced::alignment::{Horizontal, Vertical};
use iced::widget::{
    button, column, container, image, row, svg, text, text_input, Container, Image, Svg,
};
use iced::{Element, Length};

use crate::commons::{DEFAULT_AVATAR_SVG, PENCIL_SVG, SAVE_SVG};
use crate::core::user::identity::{UserAvatar, UserIdentity};
use crate::styles::UserBadgeStyle;

pub struct UserBadge<Message> {
    identity: UserIdentity,
    style: UserBadgeStyle,
    editing: bool,
    edit_value: String,
    on_avatar_click: Option<Message>,
    on_name_click: Option<Message>,
    on_edit_click: Option<Message>,
    on_save_click: Option<Message>,
    on_name_input: Option<fn(String) -> Message>,
}

pub fn user_badge<Message>(identity: UserIdentity) -> UserBadge<Message>
where
    Message: Clone,
{
    UserBadge {
        identity,
        style: UserBadgeStyle::default(),
        editing: false,
        edit_value: String::new(),
        on_avatar_click: None,
        on_name_click: None,
        on_edit_click: None,
        on_save_click: None,
        on_name_input: None,
    }
}

impl<Message: 'static + Clone> UserBadge<Message> {
    pub fn style(mut self, style: UserBadgeStyle) -> Self {
        self.style = style;
        self
    }

    pub fn editing(mut self, editing: bool, value: String) -> Self {
        self.editing = editing;
        self.edit_value = value;
        self
    }

    pub fn on_avatar_click(mut self, message: Message) -> Self {
        self.on_avatar_click = Some(message);
        self
    }

    pub fn on_name_click(mut self, message: Message) -> Self {
        self.on_name_click = Some(message);
        self
    }

    pub fn on_edit_click(mut self, message: Message) -> Self {
        self.on_edit_click = Some(message);
        self
    }

    pub fn on_save_click(mut self, message: Message) -> Self {
        self.on_save_click = Some(message);
        self
    }

    pub fn on_name_input(mut self, handler: fn(String) -> Message) -> Self {
        self.on_name_input = Some(handler);
        self
    }

    pub fn view(self) -> Element<'static, Message> {
        let avatar = avatar_view(
            &self.identity.avatar,
            self.style.avatar_size,
            self.on_avatar_click,
            self.style.avatar_border_width,
            self.style.accent_color,
        );

        let name_row = if self.editing {
            let mut input = text_input("Display name", &self.edit_value)
                .size(self.style.name_text_size)
                .padding(6);
            if let Some(on_input) = self.on_name_input {
                input = input.on_input(on_input);
            }
            let save = icon_button(
                SAVE_SVG,
                self.style.icon_size,
                self.on_save_click,
                self.style.accent_color,
            );
            row![input, save]
                .spacing(8)
                .align_items(iced::Alignment::Center)
        } else {
            let name_text = text(self.identity.display_name)
                .size(self.style.name_text_size)
                .horizontal_alignment(Horizontal::Left);
            let name_button = text_button(name_text, self.on_name_click, self.style.accent_color);
            let edit = icon_button(
                PENCIL_SVG,
                self.style.icon_size,
                self.on_edit_click,
                self.style.accent_color,
            );
            row![name_button, edit]
                .spacing(8)
                .align_items(iced::Alignment::Center)
        };

        let handle = text(self.identity.handle)
            .size(self.style.handle_text_size)
            .style(self.style.handle_color);

        let content = row![
            avatar,
            column![name_row, handle]
                .spacing(4)
                .align_items(iced::Alignment::Start)
        ]
        .spacing(self.style.spacing)
        .align_items(iced::Alignment::Center);

        container(content)
            .padding(self.style.padding)
            .style(iced::theme::Container::from(
                self.style.container_appearance(),
            ))
            .width(Length::Fill)
            .into()
    }
}

fn avatar_view<Message: 'static + Clone>(
    avatar: &Option<UserAvatar>,
    size: u16,
    on_click: Option<Message>,
    border_width: f32,
    accent: iced::Color,
) -> Container<'static, Message> {
    let outer_size = size as f32;
    let inner_size = (outer_size - border_width * 2.0).max(1.0);
    let padding = border_width.max(1.0).round() as u16;

    let avatar_widget: Element<'static, Message> = match avatar {
        Some(UserAvatar::Svg(svg_data)) => {
            Svg::new(svg::Handle::from_memory(svg_data.clone().into_bytes()))
                .width(Length::Fixed(inner_size))
                .height(Length::Fixed(inner_size))
                .into()
        }
        Some(UserAvatar::Png(bytes))
        | Some(UserAvatar::Jpeg(bytes))
        | Some(UserAvatar::Bmp(bytes)) => Image::new(image::Handle::from_memory(bytes.clone()))
            .width(Length::Fixed(inner_size))
            .height(Length::Fixed(inner_size))
            .into(),
        None => Svg::new(svg::Handle::from_memory(
            DEFAULT_AVATAR_SVG.as_bytes().to_vec(),
        ))
        .width(Length::Fixed(inner_size))
        .height(Length::Fixed(inner_size))
        .into(),
    };

    let avatar_element = if let Some(message) = on_click {
        button(avatar_widget)
            .padding(0)
            .style(iced::theme::Button::Text)
            .on_press(message)
            .into()
    } else {
        avatar_widget
    };

    container(avatar_element)
        .width(Length::Fixed(outer_size))
        .height(Length::Fixed(outer_size))
        .padding(padding)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(iced::theme::Container::from(
            iced::widget::container::Appearance {
                border: iced::Border {
                    color: accent,
                    width: border_width,
                    radius: (outer_size / 2.0).into(),
                },
                ..iced::widget::container::Appearance::default()
            },
        ))
}

fn icon_button<Message: 'static + Clone>(
    icon_svg: &str,
    size: u16,
    message: Option<Message>,
    _accent: iced::Color,
) -> Element<'static, Message> {
    let icon = Svg::new(svg::Handle::from_memory(icon_svg.as_bytes().to_vec()))
        .width(Length::Fixed(size as f32))
        .height(Length::Fixed(size as f32));

    if let Some(message) = message {
        button(icon)
            .padding(4)
            .style(iced::theme::Button::Text)
            .on_press(message)
            .into()
    } else {
        container(icon).padding(4).into()
    }
}

fn text_button<'a, Message: 'static + Clone>(
    content: iced::widget::Text<'a>,
    message: Option<Message>,
    accent: iced::Color,
) -> Element<'a, Message> {
    if let Some(message) = message {
        button(content)
            .padding(0)
            .style(iced::theme::Button::Text)
            .on_press(message)
            .into()
    } else {
        content.style(accent).into()
    }
}
