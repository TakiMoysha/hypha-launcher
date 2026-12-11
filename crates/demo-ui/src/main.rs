use iced::keyboard;
use iced::widget::{
    button, center_x, center_y, checkbox, column, container, pick_list, progress_bar, row, rule,
    scrollable, slider, space, text, text_input, toggler,
};
use iced::{Center, Element, Fill, Font, Shrink, Subscription, Theme};

mod theme;
use theme::{ThemeKind, Tokens};

pub fn main() -> iced::Result {
    iced::application(Styling::default, Styling::update, Styling::view)
        // Шрифты из assets/fonts загружаются один раз при старте.
        .font(theme::FONT_UI)
        .font(theme::FONT_MONO)
        .default_font(Font::with_name(theme::FONT_UI_NAME))
        .subscription(Styling::subscription)
        .theme(Styling::theme)
        .style(|state, _theme| state.tokens().style())
        .run()
}

#[derive(Default)]
struct Styling {
    theme: ThemeKind,
    input_value: String,
    slider_value: f32,
    checkbox_value: bool,
    toggler_value: bool,
}

#[derive(Debug, Clone)]
enum Message {
    ThemeChanged(ThemeKind),
    InputChanged(String),
    ButtonPressed,
    SliderChanged(f32),
    CheckboxToggled(bool),
    TogglerToggled(bool),
    PreviousTheme,
    NextTheme,
    ClearTheme,
}

impl Styling {
    /// Токены текущей темы — их же использует [`Self::theme`].
    fn tokens(&self) -> Tokens {
        Tokens::for_kind(self.theme)
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::ThemeChanged(theme) => {
                self.theme = theme;
            }
            Message::InputChanged(value) => self.input_value = value,
            Message::ButtonPressed => {}
            Message::SliderChanged(value) => self.slider_value = value,
            Message::CheckboxToggled(value) => self.checkbox_value = value,
            Message::TogglerToggled(value) => self.toggler_value = value,
            Message::PreviousTheme | Message::NextTheme => {
                let current = ThemeKind::ALL
                    .iter()
                    .position(|candidate| *candidate == self.theme)
                    .unwrap_or(0);

                self.theme = if matches!(message, Message::NextTheme) {
                    ThemeKind::ALL[(current + 1) % ThemeKind::ALL.len()]
                } else if current == 0 {
                    *ThemeKind::ALL
                        .last()
                        .expect("ThemeKind::ALL must not be empty")
                } else {
                    ThemeKind::ALL[current - 1]
                };
            }
            Message::ClearTheme => {
                self.theme = ThemeKind::default();
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let tokens = self.tokens();

        let choose_theme = column![
            text("Theme:"),
            pick_list(ThemeKind::ALL, Some(self.theme), Message::ThemeChanged)
                .width(Fill),
        ]
        .spacing(10);

        let text_input = text_input("Type something...", &self.input_value)
            .on_input(Message::InputChanged)
            .padding(10)
            .size(20)
            .style(move |_, status| theme::style::text_field(&tokens, status));

        let buttons = {
            let styles = [
                ("Primary", button::primary as fn(&Theme, _) -> _),
                ("Secondary", button::secondary),
                ("Success", button::success),
                ("Warning", button::warning),
                ("Danger", button::danger),
            ];

            let styled_button = |label| button(text(label).width(Fill).center()).padding(10);

            column![
                // Нейтральная кнопка на токенах: field_bg → hover → pressed.
                row![
                    styled_button("Default")
                        .on_press(Message::ButtonPressed)
                        .style(move |_, status| theme::style::neutral_button(&tokens, status)),
                    styled_button("Default")
                        .style(move |_, status| theme::style::neutral_button(&tokens, status)),
                ]
                .spacing(10)
                .align_y(Center),
                row(styles
                    .into_iter()
                    .map(|(name, style)| styled_button(name)
                        .on_press(Message::ButtonPressed)
                        .style(style)
                        .into()))
                .spacing(10)
                .align_y(Center),
                row(styles
                    .into_iter()
                    .map(|(name, style)| styled_button(name).style(style).into()))
                .spacing(10)
                .align_y(Center),
            ]
            .spacing(10)
        };

        let slider = || slider(0.0..=100.0, self.slider_value, Message::SliderChanged);

        let progress_bar = || progress_bar(0.0..=100.0, self.slider_value);

        let scroll_me = scrollable(column!["Scroll me!", space().height(800), "You did it!"])
            .width(Fill)
            .height(Fill)
            .auto_scroll(true)
            .spacing(10);

        let check = checkbox(self.checkbox_value)
            .label("Check me!")
            .on_toggle(Message::CheckboxToggled);

        let check_disabled = checkbox(self.checkbox_value).label("Disabled");

        let toggle = toggler(self.toggler_value)
            .label("Toggle me!")
            .on_toggle(Message::TogglerToggled);

        let disabled_toggle = toggler(self.toggler_value).label("Disabled");

        let card =
            container(column![text("Card Example").size(24), slider(), progress_bar()].spacing(20))
                .width(Fill)
                .padding(20)
                .style(move |_| theme::style::card(&tokens));

        let content = column![
            choose_theme,
            rule::horizontal(1),
            text_input,
            buttons,
            slider(),
            progress_bar(),
            text("mono: 0123456789 -=+ ()[]{}")
                .font(Font::with_name(theme::FONT_MONO_NAME)),
            row![
                scroll_me,
                rule::vertical(1),
                column![check, check_disabled, toggle, disabled_toggle].spacing(10),
            ]
            .spacing(10)
            .height(Shrink)
            .align_y(Center),
            card
        ]
        .spacing(20)
        .padding(20)
        .max_width(600);

        center_y(scrollable(center_x(content)).spacing(10))
            .padding(10)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(|event| {
            let keyboard::Event::KeyPressed {
                modified_key: keyboard::Key::Named(modified_key),
                repeat: false,
                ..
            } = event
            else {
                return None;
            };

            match modified_key {
                keyboard::key::Named::ArrowUp | keyboard::key::Named::ArrowLeft => {
                    Some(Message::PreviousTheme)
                }
                keyboard::key::Named::ArrowDown | keyboard::key::Named::ArrowRight => {
                    Some(Message::NextTheme)
                }
                keyboard::key::Named::Space => Some(Message::ClearTheme),
                _ => None,
            }
        })
    }

    fn theme(&self) -> Option<Theme> {
        Some(self.tokens().theme())
    }
}
