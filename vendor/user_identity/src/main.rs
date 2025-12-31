use iced::widget::{button, column, text};
use iced::{Alignment, Application, Command, Element, Length, Settings, Theme};
use std::time::{Duration, Instant};

use user_identity::core::user::{UserIdentity, UserIdentityStore};
use user_identity::styles::UserBadgeStyle;
use user_identity::widgets::user_badge;

pub fn main() -> iced::Result {
    Demo::run(Settings::default())
}

#[derive(Debug)]
struct Demo {
    store: UserIdentityStore,
    style: UserBadgeStyle,
    editing_name: bool,
    edit_value: String,
    last_name_click: Option<Instant>,
}

#[derive(Debug, Clone)]
enum Message {
    Reload,
    PickAvatar,
    NameClicked,
    EditName,
    NameChanged(String),
    SaveName,
}

impl Application for Demo {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        (
            Self {
                store: UserIdentityStore::new(UserIdentity::current()),
                style: UserBadgeStyle::default(),
                editing_name: false,
                edit_value: String::new(),
                last_name_click: None,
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
                let identity = UserIdentity::current();
                self.store.refresh_from_current(identity);
                self.editing_name = false;
            }
            Message::PickAvatar => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "svg"])
                    .pick_file()
                {
                    let _ = self.store.update_avatar_from_path(&path);
                }
            }
            Message::NameClicked => {
                let now = Instant::now();
                let is_double = self
                    .last_name_click
                    .map(|last| now.duration_since(last) <= Duration::from_millis(400))
                    .unwrap_or(false);
                self.last_name_click = Some(now);
                if is_double {
                    self.editing_name = true;
                    self.edit_value = self.store.identity.display_name.clone();
                }
            }
            Message::EditName => {
                self.editing_name = true;
                self.edit_value = self.store.identity.display_name.clone();
            }
            Message::NameChanged(value) => {
                self.edit_value = value;
            }
            Message::SaveName => {
                self.store
                    .update_display_name(self.edit_value.trim().to_string());
                self.editing_name = false;
            }
        }
        Command::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let badge = user_badge(self.store.identity.clone())
            .style(self.style.clone())
            .editing(self.editing_name, self.edit_value.clone())
            .on_avatar_click(Message::PickAvatar)
            .on_name_click(Message::NameClicked)
            .on_edit_click(Message::EditName)
            .on_save_click(Message::SaveName)
            .on_name_input(Message::NameChanged)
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
