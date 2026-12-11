//! Тема из другого (egui-ного) проекта, перенесённая на iced.
//!
//! Цветовой набор ([`Tokens`]) сохранён один-в-один; здесь он только выражается
//! средствами iced:
//! - [`Tokens::theme`] собирает кастомный [`iced::Theme`] с палитрой из токенов;
//! - [`style`] содержит виджет-стили, которые палитра выразить не может
//!   (карточки, нейтральные кнопки, текстовые поля);
//! - [`FONT_UI`] / [`FONT_MONO`] — шрифты, загружаемые при старте приложения.


#![allow(dead_code)]

use std::fmt;

use iced::gradient::Linear;
use iced::theme::palette::{self, Pair};
use iced::{Background, Color, Gradient, Radians, Theme};

/// Основной (пропорциональный) шрифт интерфейса.
pub static FONT_UI: &[u8] =
    include_bytes!("../../../assets/fonts/WDXLLubrifontSC-Regular.ttf");

/// Моноширинный шрифт.
pub static FONT_MONO: &[u8] =
    include_bytes!("../../../assets/fonts/SourceCodePro-Regular.ttf");

/// Семейство [`FONT_UI`] (см. [`iced::Font::with_name`]).
pub const FONT_UI_NAME: &str = "WDXL Lubrifont SC";

/// Семейство [`FONT_MONO`].
pub const FONT_MONO_NAME: &str = "Source Code Pro";

/// Варианты встроенной темы.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeKind {
    #[default]
    Dark,
    Darker,
    Light,
}

impl ThemeKind {
    pub const ALL: &'static [Self] = &[Self::Dark, Self::Darker, Self::Light];

    pub fn from_name(s: &str) -> Option<ThemeKind> {
        match s.to_ascii_lowercase().as_str() {
            "dark" | "default" => Some(ThemeKind::Dark),
            "darker" | "darkest" => Some(ThemeKind::Darker),
            "light" => Some(ThemeKind::Light),
            _ => None,
        }
    }
}

impl fmt::Display for ThemeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ThemeKind::Dark => "Hypha Dark",
            ThemeKind::Darker => "Hypha Darker",
            ThemeKind::Light => "Hypha Light",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub kind: ThemeKind,
    pub app_bg: Color,
    pub header_bg: Color,
    pub panel_bg: Color,
    pub tab_text: Color,
    pub tab_text_active: Color,
    pub focus: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub text: Color,
    pub text_dim: Color,
    pub text_faint: Color,
    pub icon: Color,
    pub icon_active: Color,
    pub hover: Color,
    pub pressed: Color,
    pub field_bg: Color,
    pub field_border: Color,
    pub separator: Color,
    pub row: Color,
    pub row_alt: Color,
    pub row_selected: Color,
    pub hot_text: Color,
    pub tl_bg: Color,
    pub tl_ruler_bg: Color,
    pub tl_ruler_tick: Color,
    pub tl_ruler_text: Color,
    pub cti: Color,
    pub work_area: Color,
    pub cache_green: Color,
    /// Полоса кеша таймлайна для кадров на диске (не в RAM).
    pub cache_blue: Color,
    pub keyframe: Color,
    pub keyframe_selected: Color,
    pub pasteboard: Color,
    pub timecode: Color,
    pub danger: Color,
    pub warning: Color,
    pub radius: f32,
    pub radius_sm: f32,
    pub gap: f32,
    pub tab_h: f32,
    pub row_h: f32,
    /// Использовать мягкие вертикальные градиенты вместо плоских заливок.
    pub gradients: bool,
}

impl Tokens {
    pub fn for_kind(kind: ThemeKind) -> Self {
        let rgb = Color::from_rgb8;

        let dark = Tokens {
            kind,
            app_bg: rgb(0x12, 0x12, 0x12),
            header_bg: rgb(0x1f, 0x1f, 0x1f),
            panel_bg: rgb(0x23, 0x23, 0x23),
            tab_text: rgb(0x9a, 0x9a, 0x9a),
            tab_text_active: rgb(0xe3, 0xe3, 0xe3),
            focus: rgb(0x2d, 0x8c, 0xeb),
            accent: rgb(0x2d, 0x8c, 0xeb),
            accent_hover: rgb(0x4a, 0xa0, 0xf5),
            text: rgb(0xc8, 0xc8, 0xc8),
            text_dim: rgb(0x9a, 0x9a, 0x9a),
            text_faint: rgb(0x8c, 0x8c, 0x8c),
            icon: rgb(0xb4, 0xb4, 0xb4),
            icon_active: rgb(0xf0, 0xf0, 0xf0),
            hover: rgb(0x30, 0x30, 0x30),
            pressed: rgb(0x45, 0x45, 0x45),
            field_bg: rgb(0x17, 0x17, 0x17),
            field_border: rgb(0x3a, 0x3a, 0x3a),
            separator: rgb(0x34, 0x34, 0x34),
            row: rgb(0x23, 0x23, 0x23),
            row_alt: rgb(0x27, 0x27, 0x27),
            row_selected: rgb(0x3a, 0x3a, 0x3a),
            hot_text: rgb(0x3d, 0x8f, 0xf5),
            tl_bg: rgb(0x1b, 0x1b, 0x1b),
            tl_ruler_bg: rgb(0x23, 0x23, 0x23),
            tl_ruler_tick: rgb(0x70, 0x70, 0x70),
            tl_ruler_text: rgb(0x9a, 0x9a, 0x9a),
            cti: rgb(0x2d, 0x8c, 0xeb),
            work_area: rgb(0x4a, 0x4a, 0x4a),
            cache_green: rgb(0x3c, 0xa6, 0x4c),
            cache_blue: rgb(0x3a, 0x6f, 0xd8),
            keyframe: rgb(0xa8, 0xa8, 0xa8),
            keyframe_selected: rgb(0x3d, 0x8f, 0xf5),
            pasteboard: rgb(0x1a, 0x1a, 0x1a),
            timecode: rgb(0x3d, 0x8f, 0xf5),
            danger: rgb(0xe0, 0x4a, 0x3c),
            warning: rgb(0xe8, 0x9a, 0x2c),
            radius: 6.0,
            radius_sm: 3.0,
            gap: 4.0,
            tab_h: 30.0,
            row_h: 19.0,
            gradients: true,
        };

        match kind {
            ThemeKind::Dark => dark,
            ThemeKind::Darker => Tokens {
                app_bg: rgb(0x08, 0x08, 0x08),
                header_bg: rgb(0x16, 0x16, 0x16),
                panel_bg: rgb(0x19, 0x19, 0x19),
                row: rgb(0x19, 0x19, 0x19),
                row_alt: rgb(0x1d, 0x1d, 0x1d),
                tl_bg: rgb(0x12, 0x12, 0x12),
                tl_ruler_bg: rgb(0x19, 0x19, 0x19),
                field_bg: rgb(0x0e, 0x0e, 0x0e),
                pasteboard: rgb(0x11, 0x11, 0x11),
                ..dark
            },
            ThemeKind::Light => Tokens {
                app_bg: rgb(0xb4, 0xb4, 0xb4),
                header_bg: rgb(0xd6, 0xd6, 0xd6),
                panel_bg: rgb(0xe6, 0xe6, 0xe6),
                tab_text: rgb(0x5a, 0x5a, 0x5a),
                tab_text_active: rgb(0x14, 0x14, 0x14),
                text: rgb(0x22, 0x22, 0x22),
                text_dim: rgb(0x5a, 0x5a, 0x5a),
                text_faint: rgb(0x68, 0x68, 0x68),
                hot_text: rgb(0x00, 0x5a, 0x9c),
                timecode: rgb(0x00, 0x5a, 0x9c),
                icon: rgb(0x3c, 0x3c, 0x3c),
                icon_active: rgb(0x10, 0x10, 0x10),
                hover: rgb(0xd0, 0xd0, 0xd0),
                pressed: rgb(0xc0, 0xc0, 0xc0),
                field_bg: rgb(0xfa, 0xfa, 0xfa),
                field_border: rgb(0xaa, 0xaa, 0xaa),
                separator: rgb(0xc8, 0xc8, 0xc8),
                row: rgb(0xe6, 0xe6, 0xe6),
                row_alt: rgb(0xde, 0xde, 0xde),
                row_selected: rgb(0xaa, 0xc8, 0xf0),
                tl_bg: rgb(0xd2, 0xd2, 0xd2),
                tl_ruler_bg: rgb(0xe2, 0xe2, 0xe2),
                tl_ruler_text: rgb(0x50, 0x50, 0x50),
                pasteboard: rgb(0xa8, 0xa8, 0xa8),
                ..dark
            },
        }
    }
}

/// Маппинг токенов в iced.
impl Tokens {
    /// Простая [`palette::Palette`] из токенов.
    pub fn palette(&self) -> palette::Palette {
        palette::Palette {
            background: self.app_bg,
            text: self.text,
            primary: self.accent,
            success: self.cache_green,
            warning: self.warning,
            danger: self.danger,
        }
    }

    /// Полная [`palette::Extended`] — встроенные стили кнопок/чекбоксов/ползунков
    /// берут цвета именно из неё.
    pub fn extended(&self) -> palette::Extended {
        let t = self;
        let bg = t.app_bg;

        palette::Extended {
            background: palette::Background::new(bg, t.text),
            primary: palette::Primary {
                base: Pair::new(t.accent, t.text),
                weak: Pair::new(palette::mix(t.accent, bg, 0.6), t.text),
                strong: Pair::new(t.accent_hover, t.text),
            },
            secondary: palette::Secondary {
                base: Pair::new(t.hover, t.text),
                weak: Pair::new(t.field_bg, t.text),
                strong: Pair::new(t.pressed, t.text),
            },
            success: palette::Success {
                base: Pair::new(t.cache_green, t.text),
                weak: Pair::new(palette::mix(t.cache_green, bg, 0.6), t.text),
                strong: Pair::new(palette::deviate(t.cache_green, 0.1), t.text),
            },
            warning: palette::Warning {
                base: Pair::new(t.warning, t.text),
                weak: Pair::new(palette::mix(t.warning, bg, 0.6), t.text),
                strong: Pair::new(palette::deviate(t.warning, 0.1), t.text),
            },
            danger: palette::Danger {
                base: Pair::new(t.danger, t.text),
                weak: Pair::new(palette::mix(t.danger, bg, 0.6), t.text),
                strong: Pair::new(palette::deviate(t.danger, 0.1), t.text),
            },
            is_dark: t.kind != ThemeKind::Light,
        }
    }

    /// Кастомный iced-[`Theme`] на основе этих токенов.
    pub fn theme(&self) -> Theme {
        Theme::custom_with_fn(self.kind.to_string(), self.palette(), |_| {
            self.extended()
        })
    }

    /// Базовый стиль окна (фон и цвет текста приложения).
    pub fn style(&self) -> iced::theme::Style {
        iced::theme::Style {
            background_color: self.app_bg,
            text_color: self.text,
        }
    }

    /// Верхняя точка градиента для заливки (чуть светлее), или сама заливка,
    /// если градиенты выключены.
    pub fn grad_top(&self, c: Color) -> Color {
        if self.gradients {
            palette::mix(c, Color::WHITE, 0.06)
        } else {
            c
        }
    }

    /// Вертикальная заливка (`top` → `bottom`) из цвета `color`, либо плоская
    /// заливка, если градиенты выключены.
    pub fn gradient(&self, color: Color) -> Background {
        if self.gradients {
            Background::Gradient(Gradient::Linear(
                Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                    .add_stop(0.0, self.grad_top(color))
                    .add_stop(1.0, color),
            ))
        } else {
            Background::Color(color)
        }
    }

    /// Осветляет (b > 0) или затемняет (b < 0) серые цвета интерфейса, как
    /// ползунок яркости в After Effects. Акценты остаются.
    pub fn with_brightness(mut self, b: f32) -> Tokens {
        let b = b.clamp(-1.0, 1.0);
        if b.abs() < 1e-3 {
            return self;
        }

        // Оригинал считал в u8 (110 и 10 как порог/прибавка), здесь — в 0..=1.
        let target = 110.0 / 255.0;
        let step = 10.0 / 255.0;

        let adj = |c: &mut Color| {
            let f = |v: f32| {
                (if b > 0.0 {
                    v + (target - v).max(0.0) * b * 0.8 + step * b
                } else {
                    v * (1.0 + b * 0.6)
                })
                .clamp(0.0, 1.0)
            };
            *c = Color {
                r: f(c.r),
                g: f(c.g),
                b: f(c.b),
                a: c.a,
            };
        };

        for c in [
            &mut self.app_bg,
            &mut self.header_bg,
            &mut self.panel_bg,
            &mut self.hover,
            &mut self.pressed,
            &mut self.field_bg,
            &mut self.field_border,
            &mut self.separator,
            &mut self.row,
            &mut self.row_alt,
            &mut self.row_selected,
            &mut self.tl_bg,
            &mut self.tl_ruler_bg,
            &mut self.pasteboard,
            &mut self.work_area,
        ] {
            adj(c);
        }

        self
    }
}

/// Стили виджетов, которые не покрываются сгенерированной палитрой.
pub mod style {
    use super::Tokens;
    use iced::widget::button::Status as ButtonStatus;
    use iced::widget::text_input::Status as InputStatus;
    use iced::widget::{button, container, text_input};
    use iced::Border;

    /// Карточка: заливка `panel_bg` в рамке `field_border`.
    pub fn card(t: &Tokens) -> container::Style {
        container::Style {
            text_color: Some(t.text),
            background: Some(t.panel_bg.into()),
            border: Border {
                width: 1.0,
                radius: t.radius.into(),
                color: t.field_border,
            },
            ..container::Style::default()
        }
    }

    /// Нейтральная кнопка: `field_bg`, при наведении — `hover`, при нажатии —
    /// `pressed`.
    pub fn neutral_button(t: &Tokens, status: ButtonStatus) -> button::Style {
        let (background, text_color) = match status {
            ButtonStatus::Active => (t.field_bg, t.text),
            ButtonStatus::Hovered => (t.hover, t.tab_text_active),
            ButtonStatus::Pressed => (t.pressed, t.tab_text_active),
            ButtonStatus::Disabled => {
                (t.field_bg, t.text_faint.scale_alpha(0.5))
            }
        };

        button::Style {
            background: Some(t.gradient(background)),
            text_color,
            border: Border {
                width: 1.0,
                radius: t.radius_sm.into(),
                color: t.field_border,
            },
            ..button::Style::default()
        }
    }

    /// Текстовое поле: `field_bg`, рамка `field_border`, при фокусе — `focus`.
    pub fn text_field(t: &Tokens, status: InputStatus) -> text_input::Style {
        let border = match status {
            InputStatus::Focused { .. } => t.focus,
            _ => t.field_border,
        };

        text_input::Style {
            background: t.field_bg.into(),
            border: Border {
                width: 1.0,
                radius: t.radius_sm.into(),
                color: border,
            },
            icon: t.icon,
            placeholder: t.text_faint,
            value: t.text,
            selection: t.accent,
        }
    }
}
