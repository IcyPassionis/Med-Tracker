use iced::theme::palette::mix;
use iced::widget::container::Style;
use iced::{Background, Border, Color, Theme};

/// The one status/form chip shape: dark fill lifted 14 % toward `role`, with a
/// neutral 1 px `background.strong` rim on every state. Used by the Home status
/// chips and the Manage-Meds card chip, so every chip reads as the same object
/// and only the fill hue (plus the glyph) carries the state.
pub fn chip(theme: &Theme, role: Color) -> Style {
    let palette = theme.extended_palette();
    Style {
        background: Some(Background::Color(mix(
            palette.background.base.color,
            role,
            0.14,
        ))),
        border: Border {
            color: palette.background.strong.color,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}
