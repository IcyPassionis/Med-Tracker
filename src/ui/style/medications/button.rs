use iced::widget::button::{Status, Style};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

pub fn medication_card_button(theme: &Theme, status: Status) -> Style {
    let palette = theme.extended_palette();
    let (background, shadow_blur) = match status {
        Status::Active => (palette.background.weak.color, 12.0),
        Status::Hovered => (palette.background.strong.color, 16.0),
        Status::Pressed => (palette.background.strong.color, 6.0),
        Status::Disabled => (palette.background.weak.color, 12.0),
    };
    Style {
        background: Some(Background::Color(background)),
        text_color: palette.background.base.text,
        border: Border {
            color: palette.background.strong.color,
            width: 1.0,
            radius: 30.0.into(),
        },
        shadow: Shadow {
            color: Color::BLACK,
            offset: Vector { x: 0.0, y: 6.0 },
            blur_radius: shadow_blur,
        },
        ..Default::default()
    }
}

/// Tile in the medication form picker (icon over short label).
pub fn form_tile_button(is_selected: bool) -> impl Fn(&Theme, Status) -> Style {
    move |theme, status| {
        let palette = theme.extended_palette();
        let (background, border_color, border_width, text_color) = if is_selected {
            (
                palette.background.weak.color,
                palette.primary.base.color,
                2.0,
                palette.background.base.text,
            )
        } else {
            match status {
                Status::Active => (
                    palette.background.strong.color,
                    palette.background.strong.color,
                    1.0,
                    palette.background.base.text,
                ),
                Status::Hovered => (
                    palette.background.strong.color,
                    palette.secondary.base.color,
                    1.0,
                    palette.background.base.text,
                ),
                Status::Pressed => (
                    palette.background.neutral.color,
                    palette.background.strong.color,
                    1.0,
                    palette.background.base.text,
                ),
                Status::Disabled => (
                    palette.background.strong.color,
                    palette.background.strong.color,
                    1.0,
                    palette.secondary.base.color,
                ),
            }
        };
        Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border_color,
                width: border_width,
                radius: 20.0.into(),
            },
            ..Default::default()
        }
    }
}
