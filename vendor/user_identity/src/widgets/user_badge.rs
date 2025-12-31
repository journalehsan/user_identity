use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, image, row, svg, text, Container, Image, Svg};
use iced::{Element, Length};

use crate::commons::DEFAULT_AVATAR_SVG;
use crate::core::user::identity::{UserAvatar, UserIdentity};
use crate::styles::UserBadgeStyle;

#[derive(Debug, Clone)]
pub struct UserBadge {
    identity: UserIdentity,
    style: UserBadgeStyle,
}

pub fn user_badge(identity: UserIdentity) -> UserBadge {
    UserBadge {
        identity,
        style: UserBadgeStyle::default(),
    }
}

impl UserBadge {
    pub fn style(mut self, style: UserBadgeStyle) -> Self {
        self.style = style;
        self
    }

    pub fn view<Message: 'static>(self) -> Element<'static, Message> {
        let avatar = avatar_view(&self.identity.avatar, self.style.avatar_size);
        let name = text(self.identity.display_name)
            .size(self.style.name_text_size)
            .horizontal_alignment(Horizontal::Left);
        let handle = text(self.identity.handle)
            .size(self.style.handle_text_size)
            .style(self.style.handle_color);

        let content = row![
            avatar,
            column![name, handle]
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
            .into()
    }
}

fn avatar_view<Message: 'static>(
    avatar: &Option<UserAvatar>,
    size: u16,
) -> Container<'static, Message> {
    let avatar_widget: Element<'static, Message> = match avatar {
        Some(UserAvatar::Svg(svg_data)) => {
            Svg::new(svg::Handle::from_memory(svg_data.clone().into_bytes()))
                .width(Length::Fixed(size as f32))
                .height(Length::Fixed(size as f32))
                .into()
        }
        Some(UserAvatar::Png(bytes))
        | Some(UserAvatar::Jpeg(bytes))
        | Some(UserAvatar::Bmp(bytes)) => Image::new(image::Handle::from_memory(bytes.clone()))
            .width(Length::Fixed(size as f32))
            .height(Length::Fixed(size as f32))
            .into(),
        None => Svg::new(svg::Handle::from_memory(
            DEFAULT_AVATAR_SVG.as_bytes().to_vec(),
        ))
        .width(Length::Fixed(size as f32))
        .height(Length::Fixed(size as f32))
        .into(),
    };

    container(avatar_widget)
        .width(Length::Fixed(size as f32))
        .height(Length::Fixed(size as f32))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
}
