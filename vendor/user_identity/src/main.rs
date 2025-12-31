use iced::widget::{button, column, text};
use iced::{Alignment, Application, Command, Element, Length, Settings, Theme};

use user_identity::core::user::UserIdentity;
use user_identity::styles::UserBadgeStyle;
use user_identity::widgets::user_badge;

pub fn main() -> iced::Result {
    Demo::run(Settings::default())
}

#[derive(Debug)]
struct Demo {
    identity: UserIdentity,
    style: UserBadgeStyle,
}

#[derive(Debug, Clone)]
enum Message {
    Reload,
}

impl Application for Demo {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        (
            Self {
                identity: UserIdentity::current(),
                style: UserBadgeStyle::default(),
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "User Identity Demo".to_string()
    }

    fn update(&mut self, message: Self::Message) -> Command<Self::Message> {
        match message {
            Message::Reload => {
                self.identity = UserIdentity::current();
            }
        }
        Command::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let badge = user_badge(self.identity.clone())
            .style(self.style.clone())
            .view();

        let reload = button(text("Reload identity")).on_press(Message::Reload);

        column![badge, reload]
            .spacing(16)
            .padding(24)
            .align_items(Alignment::Start)
            .width(Length::Fill)
            .into()
    }
}
