use iced::widget::container::Style;
use iced::{Background, Border, Color, Shadow, Theme, Vector};

/// 52×52 Manage-Meds card chip. It has no status, so it takes the neutral role,
/// identical to a Pending Home chip.
pub fn form_icon_container(theme: &Theme) -> Style {
    let role = theme.extended_palette().background.strong.color;
    crate::ui::style::container::chip(theme, role)
}

pub fn backdrop(_theme: &Theme) -> Style {
    Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.4))),
        ..Default::default()
    }
}

pub fn delete_dialog(theme: &Theme) -> Style {
    let palette = theme.extended_palette();
    Style {
        background: Some(Background::Color(palette.background.base.color)),
        border: Border {
            color: palette.background.strong.color,
            width: 1.0,
            radius: 25.0.into(),
        },
        shadow: Shadow {
            color: Color::BLACK,
            offset: Vector { x: 0.0, y: 6.0 },
            blur_radius: 12.0,
        },
        ..Default::default()
    }
}
