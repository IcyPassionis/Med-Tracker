use ice::widget::container::Style;
use ice::{Background, Color, Theme};
use iced::{self as ice, Border, Shadow, Vector};

pub fn overlay_panel_container(theme: &Theme) -> Style {
    let palette = theme.extended_palette();
    Style {
        background: Some(Background::Color(palette.background.weak.color)),
        border: Border {
            color: palette.background.strong.color,
            width: 1.0,
            radius: ice::border::Radius {
                top_left: 45.0,
                top_right: 45.0,
                bottom_left: 45.0,
                bottom_right: 45.0,
            },
        },
        shadow: Shadow {
            color: Color::BLACK,
            offset: Vector { x: 0.0, y: 6.0 },
            blur_radius: 12.0,
        },
        ..Default::default()
    }
}

/// Which state a Home record chip shows. Keeps this style module free of
/// application types; the Home view maps `OccurrenceStatus` onto it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChipState {
    Pending,
    Taken,
    Skipped,
    Missed,
}

/// Home record chip: neutral rim, fill tinted by the state's palette role.
pub fn record_chip_container(state: ChipState) -> impl Fn(&Theme) -> Style {
    move |theme| {
        let p = theme.extended_palette();
        let role = match state {
            ChipState::Pending => p.background.strong.color,
            ChipState::Taken => p.success.base.color,
            ChipState::Skipped => p.warning.base.color,
            ChipState::Missed => p.danger.base.color,
        };
        crate::ui::style::container::chip(theme, role)
    }
}

pub fn schedule_container(theme: &Theme) -> Style {
    let palette = theme.extended_palette();
    Style {
        background: Some(Background::Color(palette.background.weak.color)),
        border: Border {
            color: palette.background.strong.color,
            width: 1.0,
            radius: ice::border::Radius {
                top_left: 45.0,
                top_right: 45.0,
                bottom_left: 45.0,
                bottom_right: 45.0,
            },
        },
        shadow: Shadow {
            color: Color::BLACK,
            offset: Vector { x: 0.01, y: 4.0 },
            blur_radius: 4.0,
        },
        ..Default::default()
    }
}
