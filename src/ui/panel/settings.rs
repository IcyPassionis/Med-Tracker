use crate::ui::scale::text_px;
use std::path::{Path, PathBuf};

use iced::widget::{
    Image, button, column, container, pick_list, row, scrollable, slider, text, text_input, toggler,
};
use iced::{ContentFit, Element, Fill, Length, Theme, alignment};

use crate::application::states::settings::{MAX_FONT_SIZE, MIN_FONT_SIZE, Settings};
use crate::i18n::{t, tr};
use crate::ui::style::button::bordered_button;
use crate::ui::style::settings::button::category_button;
use crate::ui::style::settings::container::{setting_row as setting_row_style, settings_surface};

#[derive(Debug, Clone)]
pub struct Settingsui {
    section: Section,
    auto_startup_error: Option<String>,
    auto_startup_available: bool,
    languages: Vec<crate::i18n::LanguageInfo>,
}

impl Settingsui {
    pub fn new() -> Settingsui {
        Self {
            section: Section::Main,
            auto_startup_error: None,
            auto_startup_available: true,
            languages: crate::i18n::discover_languages(),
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
                    t("options.language"),
                    self.languages
                        .iter()
                        .find(|info| info.id == settings.language)
                        .map_or_else(|| settings.language.clone(), |info| info.name.clone()),
                    "icons/language.png",
                    Section::Language,
                ),
                category_card(
                    t("options.appearance"),
                    theme_summary(settings),
                    "icons/paint.png",
                    Section::Theme,
                ),
            ]
            .spacing(20)
            .width(Fill),
            row![
                category_card(
                    t("options.sound"),
                    sound_summary(settings),
                    sound_icon(settings),
                    Section::Sound,
                ),
                category_card(
                    t("options.system"),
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
            column![text(t("options.title")).size(text_px(30.0)), category_grid]
                .spacing(24)
                .width(Fill)
                .align_x(alignment::Horizontal::Center),
        )
    }

    fn language_view<'a>(&self, settings: &'a Settings) -> Element<'a, Message> {
        let selected = self
            .languages
            .iter()
            .find(|info| info.id == settings.language)
            .cloned();
        let language_selector = pick_list(
            self.languages.clone(),
            selected,
            |info: crate::i18n::LanguageInfo| Message::SelectLanguage(info.id),
        )
        .text_size(text_px(16.0))
        .width(Length::Fixed(220.0));

        self.detail_view(
            t("options.language"),
            "icons/language.png",
            column![setting_row(
                t("options.language"),
                t("options.language.description"),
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
            text(tr("options.theme.px", &[&settings.font_size]))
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
        let gtk_button = button(text(t("options.theme.apply_gtk")).size(text_px(16.0)))
            .style(bordered_button)
            .padding([10, 18])
            .on_press(Message::ApplyGtkTheme);

        self.detail_view(
            t("options.appearance"),
            "icons/paint.png",
            column![
                setting_row(
                    t("options.theme.follow_system"),
                    t("options.theme.follow_system.description"),
                    follow_system.into(),
                ),
                setting_row(
                    t("options.theme.text_size"),
                    t("options.theme.text_size.description"),
                    font_size.into(),
                ),
                setting_row(
                    t("options.theme.iced"),
                    t("options.theme.iced.description"),
                    theme_selector.into(),
                ),
                setting_row(
                    t("options.theme.gtk"),
                    t("options.theme.gtk.description"),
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
            text(tr(
                "options.sound.percent",
                &[&format!("{:.0}", settings.sound_volume * 100.0)]
            ))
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
            .map(str::to_string)
            .unwrap_or_else(|| t("options.sound.default_alarm"));
        let choose_sound = button(text(t("options.sound.choose_file")).size(text_px(16.0)))
            .style(bordered_button)
            .padding([10, 18])
            .on_press(Message::ChooseSoundFile);

        self.detail_view(
            t("options.sound"),
            sound_icon(settings),
            column![
                setting_row(
                    t("options.sound.alarm_sound"),
                    t("options.sound.alarm_sound.description"),
                    sound_enabled.into(),
                ),
                setting_row(
                    t("options.sound.volume"),
                    t("options.sound.volume.description"),
                    volume.into(),
                ),
                setting_row(t("options.sound.current"), sound_path, choose_sound.into(),),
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
                t("options.system.start_with_system"),
                t("options.system.start_with_system.description"),
                toggler(settings.is_auto_startup)
                    .on_toggle(Message::ToggleAutoStartup)
                    .size(24)
                    .into(),
            )]
            .spacing(6)
        } else {
            column![setting_row(
                t("options.system.start_with_system"),
                t("options.system.unavailable.description"),
                text(t("options.system.unavailable"))
                    .size(text_px(14.0))
                    .into(),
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
            t("options.system"),
            "icons/settings.png",
            column![
                setting_row(
                    t("options.system.minimize_to_tray"),
                    t("options.system.minimize_to_tray.description"),
                    minimize_to_tray.into(),
                ),
                auto_startup_setting,
                setting_row(
                    t("options.system.alarm_time"),
                    t("options.system.alarm_time.description"),
                    alarm_time.into(),
                ),
            ]
            .spacing(16),
        )
    }

    fn detail_view<'a>(
        &self,
        title: String,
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
                if section == Section::Language {
                    // Pick up language files dropped in while the app was running.
                    self.languages = crate::i18n::discover_languages();
                }
                self.section = section;
                false
            }
            Message::BackToMain => {
                self.section = Section::Main;
                false
            }
            Message::SelectLanguage(language) => {
                // Keep the saved language unchanged when its file cannot be loaded.
                if settings.language == language || !crate::i18n::set_language(&language) {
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
    label: String,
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
    title: String,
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
        t("options.theme.system_default")
    }
}

fn sound_summary(settings: &Settings) -> String {
    if settings.sound_enabled {
        tr(
            "options.sound.enabled_percent",
            &[&format!("{:.0}", settings.sound_volume * 100.0)],
        )
    } else {
        t("options.sound.disabled")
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
        t("options.system.tray_on")
    } else {
        t("options.system.tray_off")
    };
    let startup = if !auto_startup_available {
        t("options.system.startup_unavailable")
    } else if settings.is_auto_startup {
        t("options.system.startup_on")
    } else {
        t("options.system.startup_off")
    };
    tr("options.system.summary", &[&tray, &startup])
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
