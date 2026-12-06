use super::takentime::{TakenInput, TakenTimeError, local_to_utc, resolve_taken_time};
use crate::application::states::medicationtracker::MedicationTracker;
use crate::i18n::{t, tr};
use crate::ui::macros::button_with_icon;
use crate::ui::scale::text_px;
use crate::ui::style;
use crate::ui::style::alarm::button::{alarm_action_button, alarm_take_button};
use crate::ui::style::medications::container::backdrop;
use crate::ui::style::time::container::overlay_panel_container;
use chrono::{Local, Utc};
use iced::Length::Fill;
use iced::widget::{Image, button, column, container, row, text, text_input};
use iced::{ContentFit, Element, Padding, alignment};

#[derive(Debug, Clone, PartialEq)]
enum Section {
    Choice,
    ExactTime,
}

pub struct TakenPanel {
    record_id: Option<String>,
    section: Section,
    input: TakenInput,
    warning: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Open(String),
    TakeNow,
    PickExactTime,
    DayChange(String),
    MonthChange(String),
    YearChange(String),
    HourChange(String),
    MinuteChange(String),
    Confirm,
    Cancel,
}

/// Digits only, at most `max_len` of them (same rule as the other overlays).
fn is_valid_entry(value: &str, max_len: usize) -> bool {
    value.len() <= max_len && value.chars().all(|c| c.is_ascii_digit())
}

fn warning_text(error: TakenTimeError) -> String {
    match error {
        TakenTimeError::Day { days_in_month } => tr(error.message_key(), &[&days_in_month]),
        other => t(other.message_key()),
    }
}

impl TakenPanel {
    pub fn new() -> Self {
        Self {
            record_id: None,
            section: Section::Choice,
            input: TakenInput::default(),
            warning: None,
        }
    }

    pub fn open(&mut self, record_id: String) {
        self.record_id = Some(record_id);
        self.section = Section::Choice;
        self.input = TakenInput::default();
        self.warning = None;
    }

    pub fn view(&self) -> Option<Element<'_, Message>> {
        self.record_id.as_ref()?;

        let content = match self.section {
            Section::Choice => self.choice_view(),
            Section::ExactTime => self.exact_time_view(),
        };

        let overlay = container(container(content).center(Fill))
            .style(backdrop)
            .width(Fill)
            .height(Fill);

        Some(overlay.into())
    }

    fn choice_view(&self) -> Element<'_, Message> {
        let header = row![
            text(t("taken.question")).size(text_px(18.0)).width(Fill),
            button(button_with_icon!("icons/cross.png", 30, 10))
                .style(style::time::button::overlay_close_button)
                .padding(5)
                .on_press(Message::Cancel),
        ]
        .align_y(alignment::Vertical::Center);

        let buttons = column![
            button(
                container(text(t("taken.now")).size(text_px(16.0)))
                    .center_x(Fill)
                    .center_y(Fill)
            )
            .style(alarm_take_button)
            .width(Fill)
            .height(48)
            .padding(12)
            .on_press(Message::TakeNow),
            button(
                container(text(t("taken.pick_exact_time")).size(text_px(16.0)))
                    .center_x(Fill)
                    .center_y(Fill)
            )
            .style(alarm_action_button)
            .width(Fill)
            .height(48)
            .padding(12)
            .on_press(Message::PickExactTime),
        ]
        .spacing(12);

        container(
            column![header, buttons]
                .padding(Padding::new(30.0))
                .spacing(20),
        )
        .style(overlay_panel_container)
        .width(320)
        .into()
    }

    fn exact_time_view(&self) -> Element<'_, Message> {
        let header = row![
            text(t("taken.exact_time.title"))
                .size(text_px(22.0))
                .width(Fill),
            button(button_with_icon!("icons/cross.png", 30, 10))
                .style(style::time::button::overlay_close_button)
                .padding(5)
                .on_press(Message::Cancel),
        ]
        .align_y(alignment::Vertical::Center);

        let date_row = row![
            text_input(&t("taken.exact_time.day_placeholder"), &self.input.day)
                .on_input(Message::DayChange)
                .width(70)
                .size(text_px(24.0)),
            text("-").size(text_px(24.0)),
            text_input(&t("taken.exact_time.month_placeholder"), &self.input.month)
                .on_input(Message::MonthChange)
                .width(70)
                .size(text_px(24.0)),
            text("-").size(text_px(24.0)),
            text_input(&t("taken.exact_time.year_placeholder"), &self.input.year)
                .on_input(Message::YearChange)
                .width(100)
                .size(text_px(24.0)),
        ]
        .spacing(8)
        .align_y(alignment::Vertical::Center);

        let time_row = row![
            text_input(&t("taken.exact_time.hour_placeholder"), &self.input.hour)
                .on_input(Message::HourChange)
                .width(70)
                .size(text_px(24.0)),
            text(":").size(text_px(24.0)),
            text_input(
                &t("taken.exact_time.minute_placeholder"),
                &self.input.minute
            )
            .on_input(Message::MinuteChange)
            .width(70)
            .size(text_px(24.0)),
        ]
        .spacing(8)
        .align_y(alignment::Vertical::Center);

        let done_button = button(
            container(text(t("taken.exact_time.done")).size(text_px(16.0)))
                .center_x(Fill)
                .center_y(Fill),
        )
        .style(style::time::button::add_button)
        .width(Fill)
        .height(48)
        .padding(12)
        .on_press(Message::Confirm);

        let mut content = column![
            header,
            column![
                text(t("taken.exact_time.date")).size(text_px(16.0)),
                date_row
            ]
            .spacing(8),
            column![
                text(t("taken.exact_time.time")).size(text_px(16.0)),
                time_row
            ]
            .spacing(8),
        ]
        .spacing(20);

        if let Some(warning) = &self.warning {
            let warning_text = text(warning)
                .size(text_px(14.0))
                .style(|theme: &iced::Theme| iced::widget::text::Style {
                    color: Some(theme.extended_palette().danger.base.color),
                });
            content = content.push(warning_text);
        }

        content = content.push(done_button);

        container(content.padding(Padding::new(30.0)))
            .style(overlay_panel_container)
            .width(360)
            .into()
    }

    pub fn update(&mut self, tracker: &mut MedicationTracker, msg: Message) -> Option<String> {
        match msg {
            Message::Open(id) => self.handle_open(id),
            Message::TakeNow => self.handle_take_now(tracker),
            Message::PickExactTime => self.handle_pick_exact_time(),
            Message::DayChange(v) => self.edit(v, 2, |input| &mut input.day),
            Message::MonthChange(v) => self.edit(v, 2, |input| &mut input.month),
            Message::YearChange(v) => self.edit(v, 4, |input| &mut input.year),
            Message::HourChange(v) => self.edit(v, 2, |input| &mut input.hour),
            Message::MinuteChange(v) => self.edit(v, 2, |input| &mut input.minute),
            Message::Confirm => self.handle_confirm(tracker),
            Message::Cancel => self.handle_cancel(),
        }
    }

    fn handle_open(&mut self, id: String) -> Option<String> {
        self.open(id);
        None
    }

    fn handle_take_now(&mut self, tracker: &mut MedicationTracker) -> Option<String> {
        let id = self.record_id.take()?;
        tracker.mark_as_taken_at(&id, Utc::now());
        self.section = Section::Choice;
        Some(id)
    }

    /// Every field starts as the current local date and time and stays editable.
    fn handle_pick_exact_time(&mut self) -> Option<String> {
        self.input = TakenInput::from_local(Local::now().naive_local());
        self.warning = None;
        self.section = Section::ExactTime;
        None
    }

    fn edit(
        &mut self,
        value: String,
        max_len: usize,
        field: impl FnOnce(&mut TakenInput) -> &mut String,
    ) -> Option<String> {
        if is_valid_entry(&value, max_len) {
            *field(&mut self.input) = value;
            self.warning = None;
        }
        None
    }

    fn handle_confirm(&mut self, tracker: &mut MedicationTracker) -> Option<String> {
        let id = self.record_id.clone()?;
        let Some(scheduled) = tracker
            .records
            .iter()
            .find(|record| record.id == id)
            .map(|record| record.time)
        else {
            // The record vanished (e.g. deleted elsewhere); close instead of dead-ending.
            self.close();
            return None;
        };
        match resolve_taken_time(&self.input, Utc::now(), scheduled, local_to_utc) {
            Ok(taken_at) => {
                self.close();
                tracker.mark_as_taken_at(&id, taken_at);
                Some(id)
            }
            Err(error) => {
                self.warning = Some(warning_text(error));
                None
            }
        }
    }

    fn handle_cancel(&mut self) -> Option<String> {
        self.close();
        None
    }

    fn close(&mut self) {
        self.record_id = None;
        self.section = Section::Choice;
        self.warning = None;
        self.input = TakenInput::default();
    }
}
