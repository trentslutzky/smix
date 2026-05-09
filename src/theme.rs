use iced::{
    color,
    widget::{button, container, slider, text},
    Background, Border, Color, Shadow, Theme,
    theme::Palette,
};

pub const ACCENT: Color = color!(0x56e89b);
pub const BG: Color = color!(0x0e0e10);
pub const CARD: Color = color!(0x18181b);
pub const RAIL: Color = color!(0x27272a);
pub const TEXT: Color = color!(0xe4e4e7);
pub const TEXT_DIM: Color = color!(0x71717a);
pub const MUTED_TINT: Color = color!(0x3f3f46);

pub fn build() -> Theme {
    Theme::custom(
        "mixer".to_string(),
        Palette {
            background: BG,
            text: TEXT,
            primary: ACCENT,
            success: ACCENT,
            danger: color!(0xf87171),
        },
    )
}

pub fn card(theme: &Theme) -> container::Style {
    let _ = theme;
    container::Style {
        background: Some(Background::Color(CARD)),
        border: Border {
            radius: 8.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        text_color: Some(TEXT),
        shadow: Shadow::default(),
    }
}

pub fn app_name(_theme: &Theme) -> text::Style {
    text::Style {
        color: Some(TEXT),
    }
}

pub fn percent_label(_theme: &Theme) -> text::Style {
    text::Style {
        color: Some(TEXT_DIM),
    }
}

pub fn volume_slider(theme: &Theme, status: slider::Status) -> slider::Style {
    let _ = theme;
    let thumb_color = match status {
        slider::Status::Hovered | slider::Status::Dragged => ACCENT,
        slider::Status::Active => ACCENT,
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (Background::Color(ACCENT), Background::Color(RAIL)),
            width: 4.0,
            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Rectangle {
                width: 12,
                border_radius: 3.0.into(),
            },
            background: Background::Color(thumb_color),
            border_color: Color::TRANSPARENT,
            border_width: 0.0,
        },
    }
}

pub fn mute_button(muted: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, fg) = if muted {
            (ACCENT, BG)
        } else {
            match status {
                button::Status::Hovered => (MUTED_TINT, TEXT),
                _ => (Color::TRANSPARENT, TEXT_DIM),
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                radius: 4.0.into(),
                width: 1.0,
                color: if muted { ACCENT } else { RAIL },
            },
            shadow: Shadow::default(),
        }
    }
}
