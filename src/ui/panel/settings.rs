use crate::ui::scale::text_px;
use std::path::{Path, PathBuf};

use iced::widget::{
    Image, button, column, container, pick_list, row, scrollable, slider, text, text_input, toggler,
};
use iced::{ContentFit, Element, Fill, Length, Theme, alignment};

use crate::application::states::settings::{MAX_FONT_SIZE, MIN_FONT_SIZE, Settings};
use crate::ui::style::button::bordered_button;
use crate::ui::style::settings::button::category_button;
use crate::ui::style::settings::container::{setting_row as setting_row_style, settings_surface};

#[derive(Debug, Clone)]
pub struct Settingsui {
    section: Section,
    auto_startup_error: Option<String>,
    auto_startup_available: bool,
}

impl Settingsui {
    pub fn new() -> Settingsui {
        Self {
            section: Section::Main,
            auto_startup_error: None,
            auto_startup_available: true,
        }
    }

    pub fn set_section_to_main(&mut self) {
        self.section = Section::Main;
    }

    pub fn set_auto_startup_error(&mut self, error: Option<String>) {
        self.auto_startup_error = error;
    }

    pub fn set_auto_startup_available(&mut self, available: bool) {
        self.auto_startup_available = available;
    }

    pub fn view<'a>(&self, settings: &'a Settings) -> Element<'a, Message> {
        match self.section {
            Section::Main => self.main_view(settings),
            Section::Language => self.language_view(settings),
            Section::Theme => self.theme_view(settings),
            Section::Sound => self.sound_view(settings),
            Section::System => self.system_view(settings),
        }
    }

    fn main_view<'a>(&self, settings: &'a Settings) -> Element<'a, Message> {
        let category_grid = column![
            row![
                category_card(
                    "Language",
                    settings.language.clone(),
                    "icons/language.png",
                    Section::Language,
                ),
                category_card(
                    "Appearance",
                    theme_summary(settings),
                    "icons/paint.png",
                    Section::Theme,
                ),
            ]
            .spacing(20)
            .width(Fill),
            row![
                category_card(
                    "Sound",
                    sound_summary(settings),
                    sound_icon(settings),
                    Section::Sound,
                ),
                category_card(
                    "System",
                    system_summary(settings, self.auto_startup_available),
                    "icons/settings.png",
                    Section::System,
                ),
            ]
            .spacing(20)
            .width(Fill),
        ]
        .spacing(20)
        .width(Fill);

        centered_scrollable(
            column![text("Options").size(text_px(30.0)), category_grid]
                .spacing(24)
                .width(Fill)
                .align_x(alignment::Horizontal::Center),
        )
    }

    fn language_view<'a>(&self, settings: &'a Settings) -> Element<'a, Message> {
        let language_selector = pick_list(
            vec!["English".to_string()],
            Some(settings.language.clone()),
            Message::SelectLanguage,
        )
        .text_size(text_px(16.0))
        .width(Length::Fixed(220.0));

        self.detail_view(
            "Language",
            "icons/language.png",
            column![setting_row(
                "Language",
                "Choose the application language.".to_string(),
                language_selector.into(),
            )]
            .spacing(16),
        )
    }

    fn theme_view<'a>(&self, settings: &'a Settings) -> Element<'a, Message> {
        let follow_system = toggler(!settings.is_theme_changed)
            .on_toggle(Message::FollowSystemTheme)
            .size(24);
        let font_size = row![
            slider(
                MIN_FONT_SIZE as f32..=MAX_FONT_SIZE as f32,
                settings.font_size as f32,
                Message::SetFontSize,
            )
            .step(1.0_f32)
            .width(Fill),
            text(format!("{} px", settings.font_size))
                .size(text_px(16.0))
                .width(Length::Fixed(52.0)),
        ]
        .spacing(16)
        .align_y(alignment::Vertical::Center)
        .width(Fill);
        let theme_selector = pick_list(
            Theme::ALL,
            Some(settings.theme.clone()),
            Message::SelectTheme,
        )
        .text_size(text_px(16.0))
        .width(Length::Fixed(260.0));
        let gtk_button = button(text("Apply GTK Theme").size(text_px(16.0)))
            .style(bordered_button)
            .padding([10, 18])
            .on_press(Message::ApplyGtkTheme);

        self.detail_view(
            "Appearance",
            "icons/paint.png",
            column![
                setting_row(
                    "Follow system theme",
                    "Use the operating system's light or dark preference.".to_string(),
                    follow_system.into(),
                ),
                setting_row(
                    "Text size",
                    "Scale all text in the application. Changes apply immediately.".to_string(),
                    font_size.into(),
                ),
                setting_row(
                    "Iced theme",
                    "Choose one of Iced's built-in themes.".to_string(),
                    theme_selector.into(),
                ),
                setting_row(
                    "GTK theme",
                    "Read the current GTK theme colors and use them in Iced.".to_string(),
                    gtk_button.into(),
                ),
            ]
            .spacing(16),
        )
    }

    fn sound_view<'a>(&self, settings: &'a Settings) -> Element<'a, Message> {
        let volume = row![
            slider(0.0..=1.0, settings.sound_volume, Message::SetVolume)
                .step(0.01_f32)
                .width(Fill),
            text(format!("{:.0}%", settings.sound_volume * 100.0))
                .size(text_px(16.0))
                .width(Length::Fixed(52.0)),
        ]
        .spacing(16)
        .align_y(alignment::Vertical::Center)
        .width(Fill);
        let sound_enabled = toggler(settings.sound_enabled)
            .on_toggle(Message::ToggleSound)
            .size(24);
        let sound_path = Path::new(&settings.alarm_sound_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Default alarm sound")
            .to_string();
        let choose_sound = button(text("Choose Sound File").size(text_px(16.0)))
            .style(bordered_button)
            .padding([10, 18])
            .on_press(Message::ChooseSoundFile);

        self.detail_view(
            "Sound",
            sound_icon(settings),
            column![
                setting_row(
                    "Alarm sound",
                    "Enable or disable alarm playback.".to_string(),
                    sound_enabled.into(),
                ),
                setting_row(
                    "Volume",
                    "Adjust the alarm volume.".to_string(),
                    volume.into(),
                ),
                setting_row("Current alarm sound", sound_path, choose_sound.into(),),
            ]
            .spacing(16),
        )
    }

    fn system_view<'a>(&self, settings: &'a Settings) -> Element<'a, Message> {
        let minimize_to_tray = toggler(settings.is_minimize_to_tray)
            .on_toggle(Message::ToggleMinimizeToTray)
            .size(24);
        let alarm_time = text_input("15", &settings.alarm_time_minutes.to_string())
            .size(text_px(16.0))
            .on_input(Message::SetAlarmTime)
            .width(Length::Fixed(100.0));

        let auto_startup_setting = if self.auto_startup_available {
            column![setting_row(
                "Start with system",
                "Launch Med-Tracker when you log in to your desktop.".to_string(),
                toggler(settings.is_auto_startup)
                    .on_toggle(Message::ToggleAutoStartup)
                    .size(24)
                    .into(),
            )]
            .spacing(6)
        } else {
            column![setting_row(
                "Start with system",
                "Not available in the AppImage build. Use your desktop's autostart settings instead.".to_string(),
                text("Unavailable").size(text_px(14.0)).into(),
            )]
            .spacing(6)
        };
        let auto_startup_setting = if let Some(error) = &self.auto_startup_error {
            auto_startup_setting.push(text(error.clone()).size(text_px(13.0)).style(
                |theme: &Theme| iced::widget::text::Style {
                    color: Some(theme.extended_palette().danger.base.color),
                },
            ))
        } else {
            auto_startup_setting
        };

        self.detail_view(
            "System",
            "icons/settings.png",
            column![
                setting_row(
                    "Minimize to tray icon",
                    "Keep the application available from the system tray.".to_string(),
                    minimize_to_tray.into(),
                ),
                auto_startup_setting,
                setting_row(
                    "Alarm time",
                    "Keep alarms active for this many minutes after the scheduled time. Set to 0 for infinity.".to_string(),
                    alarm_time.into(),
                ),
            ]
            .spacing(16),
        )
    }

    fn detail_view<'a>(
        &self,
        title: &'a str,
        icon_path: &'a str,
        settings: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let settings = settings.into();
        let header = row![
            container(
                button(
                    Image::new("icons/arrow-back-up.png")
                        .content_fit(ContentFit::Contain)
                        .width(24)
                        .height(24),
                )
                .style(bordered_button)
                .padding(10)
                .on_press(Message::BackToMain),
            )
            .width(Length::FillPortion(1)),
            container(
                row![
                    Image::new(icon_path)
                        .content_fit(ContentFit::Contain)
                        .width(30)
                        .height(30),
                    text(title).size(text_px(28.0)),
                ]
                .spacing(10)
                .align_y(alignment::Vertical::Center),
            )
            .width(Length::FillPortion(2))
            .center_x(Fill),
            container("").width(Length::FillPortion(1)),
        ]
        .width(Fill)
        .align_y(alignment::Vertical::Center);

        centered_scrollable(
            container(column![header, settings].spacing(24))
                .style(settings_surface)
                .padding(24)
                .width(Fill),
        )
    }

    pub fn update(&mut self, settings: &mut Settings, message: Message) -> bool {
        match message {
            Message::OpenSection(section) => {
                self.section = section;
                false
            }
            Message::BackToMain => {
                self.section = Section::Main;
                false
            }
            Message::SelectLanguage(language) => {
                if settings.language == language {
                    false
                } else {
                    settings.language = language;
                    true
                }
            }
            Message::SelectTheme(theme) => {
                if settings.theme == theme && settings.is_theme_changed {
                    return false;
                }
                settings.theme = theme;
                settings.is_theme_changed = true;
                true
            }
            Message::FollowSystemTheme(follow_system) => {
                let is_theme_changed = !follow_system;
                if settings.is_theme_changed == is_theme_changed {
                    false
                } else {
                    settings.is_theme_changed = is_theme_changed;
                    true
                }
            }
            Message::ApplyGtkTheme => {
                settings.is_theme_changed = false;
                true
            }
            Message::SetFontSize(size) => {
                let size = (size.round() as u16).clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
                if settings.font_size == size {
                    false
                } else {
                    settings.font_size = size;
                    true
                }
            }
            Message::ToggleSound(enabled) => {
                if settings.sound_enabled == enabled {
                    false
                } else {
                    settings.sound_enabled = enabled;
                    true
                }
            }
            Message::SetVolume(volume) => {
                let volume = volume.clamp(0.0, 1.0);
                if settings.sound_volume == volume {
                    false
                } else {
                    settings.sound_volume = volume;
                    true
                }
            }
            Message::ChooseSoundFile => false,
            Message::SoundFileSelected(path) => {
                let Some(path) = path else {
                    return false;
                };
                if !crate::audio::alarm::is_decodable_sound_file(&path) {
                    eprintln!("Selected file is not a decodable sound: {}", path.display());
                    return false;
                }
                let Some(path) = path.to_str() else {
                    eprintln!("Selected sound path is not valid UTF-8: {}", path.display());
                    return false;
                };
                if settings.alarm_sound_path == path {
                    false
                } else {
                    settings.alarm_sound_path = path.to_string();
                    true
                }
            }
            Message::ToggleMinimizeToTray(enabled) => {
                if settings.is_minimize_to_tray == enabled {
                    false
                } else {
                    settings.is_minimize_to_tray = enabled;
                    true
                }
            }
            Message::ToggleAutoStartup(enabled) => {
                if settings.is_auto_startup == enabled {
                    false
                } else {
                    settings.is_auto_startup = enabled;
                    true
                }
            }
            Message::SetAlarmTime(value) => {
                if value.is_empty() || !value.chars().all(|character| character.is_ascii_digit()) {
                    return false;
                }
                let Ok(minutes) = value.parse::<u32>() else {
                    return false;
                };
                let minutes = minutes.min(1440);
                if settings.alarm_time_minutes == minutes {
                    false
                } else {
                    settings.alarm_time_minutes = minutes;
                    true
                }
            }
        }
    }
}

fn setting_row<'a>(
    label: &'a str,
    description: String,
    control: Element<'a, Message>,
) -> Element<'a, Message> {
    container(
        row![
            column![
                text(label).size(text_px(16.0)),
                text(description).size(text_px(13.0))
            ]
            .spacing(4)
            .width(Fill),
            control,
        ]
        .spacing(20)
        .align_y(alignment::Vertical::Center),
    )
    .style(setting_row_style)
    .padding([16, 20])
    .width(Fill)
    .into()
}

fn centered_scrollable<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let content = container(content)
        .width(Fill)
        .max_width(760)
        .padding([24, 0]);

    scrollable(container(content).width(Fill).center_x(Fill))
        .width(Fill)
        .height(Fill)
        .into()
}

fn category_card<'a>(
    title: &'a str,
    summary: String,
    icon_path: &'a str,
    section: Section,
) -> Element<'a, Message> {
    let content = row![
        Image::new(icon_path)
            .content_fit(ContentFit::Contain)
            .width(36)
            .height(36),
        column![
            text(title).size(text_px(20.0)),
            text(summary).size(text_px(14.0))
        ]
        .spacing(6),
    ]
    .spacing(16)
    .align_y(alignment::Vertical::Center);

    button(container(content).width(Fill).center_y(Fill))
        .on_press(Message::OpenSection(section))
        .style(category_button)
        .width(Fill)
        .height(130)
        .into()
}

fn theme_summary(settings: &Settings) -> String {
    if settings.is_theme_changed {
        settings.theme.to_string()
    } else {
        "System default".to_string()
    }
}

fn sound_summary(settings: &Settings) -> String {
    if settings.sound_enabled {
        format!("Enabled - {:.0}%", settings.sound_volume * 100.0)
    } else {
        "Disabled".to_string()
    }
}

fn sound_icon(settings: &Settings) -> &'static str {
    if settings.sound_enabled {
        "icons/soundon.png"
    } else {
        "icons/soundoff.png"
    }
}

fn system_summary(settings: &Settings, auto_startup_available: bool) -> String {
    let tray = if settings.is_minimize_to_tray {
        "Tray on"
    } else {
        "Tray off"
    };
    let startup = if !auto_startup_available {
        "startup unavailable"
    } else if settings.is_auto_startup {
        "startup on"
    } else {
        "startup off"
    };
    format!("{tray} - {startup}")
}

#[derive(Debug, Clone, PartialEq)]
pub enum Section {
    Main,
    Language,
    Theme,
    Sound,
    System,
}

#[derive(Debug, Clone)]
pub enum Message {
    OpenSection(Section),
    BackToMain,
    SelectLanguage(String),
    SelectTheme(Theme),
    FollowSystemTheme(bool),
    SetFontSize(f32),
    ApplyGtkTheme,
    ToggleSound(bool),
    SetVolume(f32),
    ChooseSoundFile,
    SoundFileSelected(Option<PathBuf>),
    ToggleMinimizeToTray(bool),
    ToggleAutoStartup(bool),
    SetAlarmTime(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appimage_build_marks_startup_as_unavailable() {
        let settings = Settings::new();
        assert!(system_summary(&settings, false).contains("startup unavailable"));
        assert!(system_summary(&settings, true).contains("startup off"));
    }

    #[test]
    fn font_size_message_clamps_and_reports_changes() {
        let mut ui = Settingsui::new();
        let mut settings = Settings::new();

        assert!(ui.update(&mut settings, Message::SetFontSize(99.0)));
        assert_eq!(settings.font_size, MAX_FONT_SIZE);
        assert!(!ui.update(&mut settings, Message::SetFontSize(99.0)));
    }
}
