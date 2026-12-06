use crate::application::medication::dosetype::DoseType;
use crate::application::medication::medicationform::MedicationForm;
use crate::application::medication::occurrencestatus::OccurrenceStatus;
use crate::application::medication::periodtype::PeriodType;
use crate::application::medication::schedule::Schedule;
use crate::application::states::medicationtracker::MedicationTracker;
use crate::i18n::{t, tr, weekday_min};
use crate::ui::macros::button_with_icon;
use crate::ui::panel::formpicker::form_tile_picker;
use crate::ui::panel::pickers::dose_type_picker;
use crate::ui::scale::text_px;
use crate::ui::style;
use crate::ui::style::time::container::overlay_panel_container;
use chrono::Weekday;
use iced::Length::{Fill, FillPortion};
use iced::widget::{
    Image, button, column, container, pick_list, row, scrollable, text, text_input,
};
use iced::{ContentFit, Element, Theme, alignment};

#[derive(Debug, Clone)]
pub enum Section {
    Options,
    MedicationEdit,
    ScheduleList,
    ScheduleEdit,
    Stock,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScheduleMode {
    Interval,
    Weekdays,
}

pub struct MedicationEditPanel {
    current_medication_id: Option<String>,
    pub section: Section,
    name_input: String,
    stock_input: String,
    pill_dose_input: String,
    dose_type: DoseType,
    form: MedicationForm,
    editing_schedule_id: Option<String>,
    schedule_mode: ScheduleMode,
    schedule_period_type: PeriodType,
    schedule_hour: String,
    schedule_minute: String,
    schedule_period_time: String,
    schedule_dose: String,
    schedule_error: Option<String>,
    selected_weekdays: Vec<Weekday>,
    stock_edit_input: String,
    name_error: Option<String>,
    stock_error: Option<String>,
    pill_dose_error: Option<String>,
    stock_edit_error: Option<String>,
    pub pending_save: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    Close,
    GoToMedicationEdit,
    GoToScheduleList,
    GoToStock,
    NameChange(String),
    StockChange(String),
    PillDoseChange(String),
    DoseTypeChange(DoseType),
    FormChange(MedicationForm),
    SaveMedicationEdit,
    BackToOptions,
    OpenNewSchedule,
    EditSchedule(String),
    DeleteSchedule(String),
    BackToOptionsFromSchedules,
    ScheduleModeChange(ScheduleMode),
    SchedulePeriodTypeChange(PeriodType),
    ToggleWeekday(Weekday),
    ScheduleHourChange(String),
    ScheduleMinuteChange(String),
    SchedulePeriodTimeChange(String),
    ScheduleDoseChange(String),
    SaveSchedule,
    BackToScheduleList,
    StockEditChange(String),
    SaveStock,
    BackToOptionsFromStock,
}

impl MedicationEditPanel {
    pub fn new() -> Self {
        Self {
            current_medication_id: None,
            section: Section::Options,
            name_input: String::new(),
            stock_input: String::new(),
            pill_dose_input: String::new(),
            dose_type: DoseType::Mg,
            form: MedicationForm::Unspecified,
            editing_schedule_id: None,
            schedule_mode: ScheduleMode::Interval,
            schedule_period_type: PeriodType::Daily,
            schedule_hour: String::new(),
            schedule_minute: String::new(),
            schedule_period_time: String::new(),
            schedule_dose: String::new(),
            schedule_error: None,
            selected_weekdays: vec![],
            stock_edit_input: String::new(),
            name_error: None,
            stock_error: None,
            pill_dose_error: None,
            stock_edit_error: None,
            pending_save: false,
        }
    }

    pub fn open(&mut self, id: String, tracker: &MedicationTracker) {
        if let Some(med) = tracker.medications.iter().find(|m| m.id == id) {
            self.name_input = med.name.clone();
            self.stock_input = med.stock.to_string();
            self.pill_dose_input = med.pill_dose.to_string();
            self.dose_type = med.dose_type;
            self.form = med.form;
            self.stock_edit_input = med.stock.to_string();
        }
        self.current_medication_id = Some(id);
        self.section = Section::Options;
        self.reset_schedule_fields();
    }

    pub fn close(&mut self) {
        self.current_medication_id = None;
        self.name_input = String::new();
        self.stock_input = String::new();
        self.pill_dose_input = String::new();
        self.dose_type = DoseType::Mg;
        self.form = MedicationForm::Unspecified;
        self.stock_edit_input = String::new();
        self.name_error = None;
        self.stock_error = None;
        self.pill_dose_error = None;
        self.stock_edit_error = None;
        self.reset_schedule_fields();
    }

    fn reset_schedule_fields(&mut self) {
        self.editing_schedule_id = None;
        self.schedule_hour = String::new();
        self.schedule_minute = String::new();
        self.schedule_period_time = String::new();
        self.schedule_dose = String::new();
        self.schedule_error = None;
        self.schedule_period_type = PeriodType::Daily;
        self.schedule_mode = ScheduleMode::Interval;
        self.selected_weekdays = vec![];
    }

    pub fn view<'a>(&self, tracker: &'a MedicationTracker) -> Option<Element<'a, Message>> {
        self.current_medication_id.as_ref()?;
        let section_view = match &self.section {
            Section::Options => self.options_overlay(tracker),
            Section::MedicationEdit => self.medication_edit_overlay(),
            Section::ScheduleList => self.schedule_list_overlay(tracker),
            Section::ScheduleEdit => self.schedule_edit_overlay(tracker),
            Section::Stock => self.stock_overlay(),
        };
        Some(
            iced::widget::stack![self.backdrop(), section_view]
                .width(Fill)
                .height(Fill)
                .into(),
        )
    }

    pub fn update(&mut self, tracker: &mut MedicationTracker, message: Message) {
        self.pending_save = false;
        match message {
            Message::Close => self.close(),

            Message::GoToMedicationEdit => self.section = Section::MedicationEdit,
            Message::GoToScheduleList => self.section = Section::ScheduleList,
            Message::GoToStock => self.section = Section::Stock,

            Message::NameChange(v) => {
                self.name_error = None;
                self.name_input = v;
            }
            Message::StockChange(v) => {
                self.stock_error = None;
                self.stock_input = v;
            }
            Message::PillDoseChange(v) => {
                self.pill_dose_error = None;
                if v.is_empty() || v.chars().all(|c| c.is_ascii_digit() || c == '.') {
                    let dots = v.chars().filter(|c| *c == '.').count();
                    if dots <= 1 {
                        self.pill_dose_input = v;
                    }
                }
            }
            Message::DoseTypeChange(v) => {
                self.dose_type = v;
                if v.is_stock_item() {
                    self.pill_dose_input = "1".to_string();
                    self.pill_dose_error = None;
                }
            }
            Message::FormChange(form) => {
                self.form = form;
                // Pre-select the form's usual unit; the user can still change it.
                if let Some(unit) = form.default_unit() {
                    self.update(tracker, Message::DoseTypeChange(unit));
                }
            }
            Message::SaveMedicationEdit => {
                let name = self.name_input.trim();
                if name.chars().count() < 3 {
                    self.name_error = Some(t("edit.name_min"));
                    return;
                }
                let parsed_stock: Option<f32> = self.stock_input.parse().ok();
                match parsed_stock {
                    None => {
                        self.stock_error = Some(t("edit.number_invalid"));
                        return;
                    }
                    Some(v) if !v.is_finite() || v < 0.0 => {
                        self.stock_error = Some(t("edit.stock_invalid"));
                        return;
                    }
                    Some(_) => {}
                }
                let parsed_pill_dose: Option<f32> = if self.dose_type.is_stock_item() {
                    Some(1.0)
                } else {
                    self.pill_dose_input.parse().ok()
                };
                match parsed_pill_dose {
                    None => {
                        self.pill_dose_error = Some(t("edit.number_invalid"));
                        return;
                    }
                    Some(v) if !v.is_finite() || v <= 0.0 => {
                        self.pill_dose_error = Some(t("edit.pill_dose_positive"));
                        return;
                    }
                    Some(_) => {}
                }
                if let Some(id) = self.current_medication_id.clone()
                    && let Some(med) = tracker.medications.iter_mut().find(|m| m.id == id)
                {
                    med.name = name.to_string();
                    med.stock = parsed_stock.unwrap();
                    med.pill_dose = parsed_pill_dose.unwrap();
                    med.dose_type = self.dose_type;
                    med.form = self.form;
                    self.pending_save = true;
                }
                self.section = Section::Options;
            }
            Message::BackToOptions => {
                self.name_error = None;
                self.stock_error = None;
                self.pill_dose_error = None;
                self.section = Section::Options;
            }

            Message::OpenNewSchedule => {
                self.reset_schedule_fields();
                self.section = Section::ScheduleEdit;
            }
            Message::EditSchedule(id) => {
                self.schedule_error = None;
                if let Some(med_id) = self.current_medication_id.clone()
                    && let Some(med) = tracker.medications.iter().find(|m| m.id == med_id)
                    && let Some(schedule) = med.schedules.iter().find(|s| s.id == id)
                {
                    self.schedule_hour = schedule.time[0].to_string();
                    self.schedule_minute = schedule.time[1].to_string();
                    self.schedule_period_time = schedule.period_time.to_string();
                    self.schedule_period_type = schedule.period_type.unwrap_or(PeriodType::Daily);
                    self.schedule_mode = if schedule.week_day.is_some() {
                        ScheduleMode::Weekdays
                    } else {
                        ScheduleMode::Interval
                    };
                    self.selected_weekdays = schedule.week_day.clone().unwrap_or_default();
                    self.schedule_dose = schedule.dose.to_string();
                    self.editing_schedule_id = Some(id.clone());
                }
                self.section = Section::ScheduleEdit;
            }
            Message::DeleteSchedule(id) => {
                let med_id = self.current_medication_id.clone();
                if let Some(med_id) = med_id {
                    if let Some(med) = tracker.medications.iter_mut().find(|m| m.id == med_id) {
                        med.schedules.retain(|s| s.id != id);
                    }
                    let today = chrono::Local::now().date_naive();
                    tracker.records.retain(|r| {
                        !(r.schedule_id == id
                            && r.time.with_timezone(&chrono::Local).date_naive() >= today
                            && matches!(r.occurrence_status, OccurrenceStatus::Pending)
                            && !r.rescheduled)
                    });
                }
            }
            Message::BackToOptionsFromSchedules => self.section = Section::Options,

            Message::ScheduleModeChange(mode) => {
                self.schedule_error = None;
                self.schedule_mode = mode;
            }
            Message::SchedulePeriodTypeChange(pt) => self.schedule_period_type = pt,
            Message::ToggleWeekday(day) => {
                self.schedule_error = None;
                if let Some(pos) = self.selected_weekdays.iter().position(|d| *d == day) {
                    self.selected_weekdays.remove(pos);
                } else {
                    self.selected_weekdays.push(day);
                }
            }
            Message::ScheduleHourChange(v) => {
                self.schedule_error = None;
                if v.is_empty() || v.chars().all(|c| c.is_ascii_digit()) {
                    self.schedule_hour = v;
                }
            }
            Message::ScheduleMinuteChange(v) => {
                self.schedule_error = None;
                if v.is_empty() || v.chars().all(|c| c.is_ascii_digit()) {
                    self.schedule_minute = v;
                }
            }
            Message::SchedulePeriodTimeChange(v) => {
                self.schedule_error = None;
                if v.is_empty() || v.chars().all(|c| c.is_ascii_digit()) {
                    self.schedule_period_time = v;
                }
            }
            Message::ScheduleDoseChange(v) => {
                self.schedule_error = None;
                if v.is_empty() || v.chars().all(|c| c.is_ascii_digit() || c == '.') {
                    let dots = v.chars().filter(|c| *c == '.').count();
                    if dots <= 1 && !v.starts_with('-') {
                        self.schedule_dose = v;
                    }
                }
            }
            Message::SaveSchedule => {
                let hour: u8 = if self.schedule_hour.is_empty() {
                    self.schedule_error = Some(t("edit.hour_required"));
                    return;
                } else {
                    match self.schedule_hour.parse::<u8>() {
                        Ok(hour) if hour <= 23 => hour,
                        _ => {
                            self.schedule_error = Some(t("edit.hour_range"));
                            return;
                        }
                    }
                };
                let minute: u8 = if self.schedule_minute.is_empty() {
                    self.schedule_error = Some(t("edit.minute_required"));
                    return;
                } else {
                    match self.schedule_minute.parse::<u8>() {
                        Ok(minute) if minute <= 59 => minute,
                        _ => {
                            self.schedule_error = Some(t("edit.minute_range"));
                            return;
                        }
                    }
                };
                let dose: f32 = self.schedule_dose.parse().unwrap_or(0.0);
                if !dose.is_finite() || dose <= 0.0 {
                    self.schedule_error = Some(t("edit.dose_positive"));
                    return;
                }
                let (period_type, period_time, week_day) = match self.schedule_mode {
                    ScheduleMode::Interval => {
                        let period_time: u8 = if self.schedule_period_time.is_empty() {
                            1
                        } else {
                            match self.schedule_period_time.parse::<u8>() {
                                Ok(period_time) if period_time > 0 => period_time,
                                _ => {
                                    self.schedule_error = Some(t("edit.repeat_interval_min"));
                                    return;
                                }
                            }
                        };
                        (Some(self.schedule_period_type), period_time, None)
                    }
                    ScheduleMode::Weekdays => {
                        if self.selected_weekdays.is_empty() {
                            self.schedule_error = Some(t("edit.select_weekday"));
                            return;
                        }
                        (None, 1, Some(self.selected_weekdays.clone()))
                    }
                };

                let med_id = self.current_medication_id.clone();
                let edit_id = self.editing_schedule_id.clone();

                if let Some(med_id) = med_id {
                    if let Some(ref eid) = edit_id {
                        let eid = eid.clone();
                        let today = chrono::Local::now().date_naive();
                        tracker.records.retain(|r| {
                            !(r.schedule_id == eid
                                && r.time.with_timezone(&chrono::Local).date_naive() >= today
                                && matches!(r.occurrence_status, OccurrenceStatus::Pending)
                                && !r.rescheduled)
                        });
                        if let Some(med) = tracker.medications.iter_mut().find(|m| m.id == med_id)
                            && let Some(s) = med.schedules.iter_mut().find(|s| s.id == eid)
                        {
                            s.time = [hour, minute];
                            s.period_time = period_time;
                            s.period_type = period_type;
                            s.week_day = week_day;
                            s.dose = dose;
                        }
                    } else {
                        if let Some(med) = tracker.medications.iter_mut().find(|m| m.id == med_id) {
                            let mut new_schedule =
                                Schedule::new([hour, minute], period_type, period_time, dose);
                            new_schedule.week_day = week_day;
                            med.schedules.push(new_schedule);
                        }
                    }
                }
                self.reset_schedule_fields();
                self.section = Section::ScheduleList;
            }
            Message::BackToScheduleList => {
                self.schedule_error = None;
                self.reset_schedule_fields();
                self.section = Section::ScheduleList;
            }

            Message::StockEditChange(v) => {
                self.stock_edit_error = None;
                self.stock_edit_input = v;
            }
            Message::SaveStock => {
                let parsed_stock: Option<f32> = self.stock_edit_input.parse().ok();
                match parsed_stock {
                    None => {
                        self.stock_edit_error = Some(t("edit.number_invalid"));
                        return;
                    }
                    Some(v) if !v.is_finite() || v < 0.0 => {
                        self.stock_edit_error = Some(t("edit.stock_invalid"));
                        return;
                    }
                    Some(v) => {
                        if let Some(id) = self.current_medication_id.clone()
                            && let Some(med) = tracker.medications.iter_mut().find(|m| m.id == id)
                        {
                            med.stock = v;
                            self.pending_save = true;
                        }
                    }
                }
                self.section = Section::Options;
            }
            Message::BackToOptionsFromStock => {
                self.stock_edit_error = None;
                self.section = Section::Options;
            }
        }
    }

    fn backdrop<'a>(&self) -> Element<'a, Message> {
        container(column![])
            .width(Fill)
            .height(Fill)
            .style(crate::ui::style::medications::container::backdrop)
            .into()
    }

    fn centered_panel<'a>(&self, content: Element<'a, Message>) -> Element<'a, Message> {
        let inner_panel = container(content)
            .style(overlay_panel_container)
            .width(FillPortion(6))
            .height(FillPortion(6));

        column![
            container(column![]).height(FillPortion(1)),
            row![
                container(row![]).width(FillPortion(1)),
                inner_panel,
                container(row![]).width(FillPortion(1)),
            ]
            .height(FillPortion(5)),
            container(column![]).height(FillPortion(1)),
        ]
        .width(Fill)
        .height(Fill)
        .into()
    }

    fn options_overlay<'a>(&self, tracker: &'a MedicationTracker) -> Element<'a, Message> {
        let med = self
            .current_medication_id
            .as_deref()
            .and_then(|id| tracker.medications.iter().find(|m| m.id == id));

        let name = med
            .map(|m| m.name.clone())
            .unwrap_or_else(|| t("edit.medication_fallback"));
        let stock = med.map(|m| m.stock).unwrap_or(0.0);
        let dose_type = med.map(|m| m.dose_type).unwrap_or_default();
        let stock_unit = med
            .map(|m| m.stock_unit_label())
            .unwrap_or_else(|| dose_type.symbol());
        let pill_dose = med.map(|m| m.pill_dose).unwrap_or(1.0);
        let schedule_count = med.map(|m| m.schedules.len()).unwrap_or(0);

        let header = row![
            text(name).size(text_px(32.0)).width(Fill).center(),
            button(button_with_icon!("icons/cross.png", 50, 10))
                .on_press(Message::Close)
                .style(style::time::button::overlay_close_button),
        ]
        .align_y(alignment::Vertical::Center);

        let mut info =
            column![text(tr("edit.stock_info", &[&stock, &stock_unit])).size(text_px(16.0))]
                .spacing(8);
        if !dose_type.is_stock_item() {
            info = info.push(
                text(tr("edit.pill_dose_info", &[&pill_dose, &dose_type])).size(text_px(16.0)),
            );
        }
        info = info.push(text(tr("edit.schedules_info", &[&schedule_count])).size(text_px(16.0)));

        let edit_btn = button(
            text(t("edit.edit_info"))
                .size(text_px(16.0))
                .width(Fill)
                .center(),
        )
        .style(style::time::button::add_button)
        .padding([12, 30])
        .width(Fill)
        .on_press(Message::GoToMedicationEdit);

        let schedules_btn = button(
            text(t("edit.schedules"))
                .size(text_px(16.0))
                .width(Fill)
                .center(),
        )
        .style(style::time::button::add_button)
        .padding([12, 30])
        .width(Fill)
        .on_press(Message::GoToScheduleList);

        let stock_btn = button(
            text(t("edit.update_stock"))
                .size(text_px(16.0))
                .width(Fill)
                .center(),
        )
        .style(style::time::button::add_button)
        .padding([12, 30])
        .width(Fill)
        .on_press(Message::GoToStock);

        let body = scrollable(
            column![
                info,
                container(column![]).height(Fill),
                edit_btn,
                schedules_btn,
                stock_btn
            ]
            .spacing(16)
            .width(Fill),
        )
        .height(Fill);

        let content = column![header, body].spacing(16).padding(30).height(Fill);

        self.centered_panel(content.into())
    }

    fn medication_edit_overlay<'a>(&self) -> Element<'a, Message> {
        let header = row![
            text(t("edit.edit_medication"))
                .size(text_px(32.0))
                .width(Fill)
                .center(),
            button(button_with_icon!("icons/cross.png", 50, 10))
                .on_press(Message::BackToOptions)
                .style(style::time::button::overlay_close_button),
        ]
        .align_y(alignment::Vertical::Center);

        let mut name_field = column![
            text(t("edit.medication_name")).size(text_px(16.0)),
            text_input(&t("edit.name_placeholder"), &self.name_input)
                .size(text_px(16.0))
                .on_input(Message::NameChange),
        ]
        .spacing(8);
        if let Some(err) = &self.name_error {
            name_field = name_field.push(text(err.clone()).size(text_px(13.0)).style(
                |theme: &Theme| iced::widget::text::Style {
                    color: Some(theme.extended_palette().danger.base.color),
                },
            ));
        }

        let mut stock_field = column![
            text(t("edit.stock")).size(text_px(16.0)),
            text_input(&t("edit.stock_placeholder"), &self.stock_input)
                .size(text_px(16.0))
                .on_input(Message::StockChange),
        ]
        .spacing(8)
        .width(FillPortion(1));
        if let Some(err) = &self.stock_error {
            stock_field = stock_field.push(text(err.clone()).size(text_px(13.0)).style(
                |theme: &Theme| iced::widget::text::Style {
                    color: Some(theme.extended_palette().danger.base.color),
                },
            ));
        }

        let dose_type_field = column![
            text(t("edit.unit_type")).size(text_px(16.0)),
            dose_type_picker(self.dose_type, Message::DoseTypeChange),
        ]
        .spacing(8)
        .width(FillPortion(1));

        let form_field = column![
            text(t("form.label")).size(text_px(16.0)),
            form_tile_picker(self.form, Message::FormChange),
        ]
        .spacing(8);

        let mut pill_dose_field = column![
            text(t("edit.pill_dose")).size(text_px(16.0)),
            text_input(&t("edit.pill_dose_placeholder"), &self.pill_dose_input)
                .size(text_px(16.0))
                .on_input(Message::PillDoseChange),
        ]
        .spacing(8);
        if let Some(err) = &self.pill_dose_error {
            pill_dose_field = pill_dose_field.push(text(err.clone()).size(text_px(13.0)).style(
                |theme: &Theme| iced::widget::text::Style {
                    color: Some(theme.extended_palette().danger.base.color),
                },
            ));
        }

        let save_btn = container(
            button(text(t("edit.save")).size(text_px(16.0)))
                .style(style::time::button::add_button)
                .padding([15, 60])
                .on_press(Message::SaveMedicationEdit),
        )
        .center_x(Fill);

        let mut edit_fields = column![
            name_field,
            form_field,
            row![stock_field, dose_type_field].spacing(20)
        ]
        .spacing(20)
        .width(Fill);
        // Items counted one by one have no "amount per piece".
        if !self.dose_type.is_stock_item() {
            edit_fields = edit_fields.push(pill_dose_field);
        }
        let form = scrollable(edit_fields).spacing(10).height(Fill);

        let content = column![header, form, save_btn]
            .spacing(20)
            .padding(30)
            .height(Fill);

        self.centered_panel(content.into())
    }

    fn schedule_list_overlay<'a>(&self, tracker: &'a MedicationTracker) -> Element<'a, Message> {
        let header = row![
            text(t("edit.schedules"))
                .size(text_px(32.0))
                .width(Fill)
                .center(),
            button(button_with_icon!("icons/cross.png", 50, 10))
                .on_press(Message::BackToOptionsFromSchedules)
                .style(style::time::button::overlay_close_button),
        ]
        .align_y(alignment::Vertical::Center);

        let schedules = self
            .current_medication_id
            .as_deref()
            .and_then(|id| tracker.medications.iter().find(|m| m.id == id))
            .map(|m| m.schedules.as_slice())
            .unwrap_or(&[]);

        let dose_type_str = self
            .current_medication_id
            .as_deref()
            .and_then(|id| tracker.medications.iter().find(|m| m.id == id))
            .map(|m| format!("{}", m.dose_type))
            .unwrap_or_default();

        let schedule_list: Element<'a, Message> = if schedules.is_empty() {
            scrollable(
                container(text(t("edit.no_schedules")).size(text_px(14.0)).center())
                    .width(Fill)
                    .padding([20, 0]),
            )
            .height(Fill)
            .into()
        } else {
            let mut rows = column![].spacing(8);
            for schedule in schedules {
                let time_str = format!("{:02}:{:02}", schedule.time[0], schedule.time[1]);
                let dose_str = format!("{} {}", schedule.dose, dose_type_str);
                let period_str = match &schedule.period_type {
                    Some(pt) => tr("edit.period_summary", &[pt, &schedule.period_time]),
                    None => t("edit.weekdays"),
                };
                let row_content = row![
                    text(time_str).size(text_px(16.0)).width(FillPortion(1)),
                    text(dose_str).size(text_px(14.0)).width(FillPortion(1)),
                    text(period_str).size(text_px(14.0)).width(Fill),
                ]
                .spacing(10)
                .align_y(alignment::Vertical::Center);

                let schedule_id = schedule.id.clone();
                let schedule_row = row![
                    button(row_content)
                        .style(style::time::button::add_button)
                        .padding([12, 20])
                        .width(Fill)
                        .on_press(Message::EditSchedule(schedule_id.clone())),
                    button(button_with_icon!("icons/cross.png", 20, 6))
                        .style(style::time::button::overlay_close_button)
                        .padding(8)
                        .on_press(Message::DeleteSchedule(schedule_id)),
                ]
                .spacing(8)
                .align_y(alignment::Vertical::Center);

                rows = rows.push(schedule_row);
            }
            scrollable(rows).height(Fill).into()
        };

        let add_btn = container(
            button(text(t("edit.add_new_schedule")).size(text_px(16.0)))
                .style(style::time::button::add_button)
                .padding([12, 30])
                .on_press(Message::OpenNewSchedule),
        )
        .center_x(Fill);

        let content = column![
            header,
            schedule_list,
            container(column![]).height(Fill),
            add_btn,
        ]
        .spacing(20)
        .padding(30)
        .height(Fill);

        self.centered_panel(content.into())
    }

    fn schedule_edit_overlay<'a>(&self, tracker: &'a MedicationTracker) -> Element<'a, Message> {
        let is_editing = self.editing_schedule_id.is_some();
        let title = if is_editing {
            t("edit.edit_schedule_title")
        } else {
            t("edit.new_schedule_title")
        };

        let header = row![
            text(title).size(text_px(32.0)).width(Fill).center(),
            button(button_with_icon!("icons/cross.png", 50, 10))
                .on_press(Message::BackToScheduleList)
                .style(style::time::button::overlay_close_button),
        ]
        .align_y(alignment::Vertical::Center);

        let interval_active = self.schedule_mode == ScheduleMode::Interval;
        let mode_toggle = row![
            button(text(t("edit.interval")).size(text_px(16.0)))
                .style(style::time::button::calendar_button(interval_active, false))
                .padding([10, 20])
                .on_press(Message::ScheduleModeChange(ScheduleMode::Interval)),
            button(text(t("edit.weekdays")).size(text_px(16.0)))
                .style(style::time::button::calendar_button(
                    !interval_active,
                    false
                ))
                .padding([10, 20])
                .on_press(Message::ScheduleModeChange(ScheduleMode::Weekdays)),
        ]
        .spacing(8);

        let time_row = row![
            column![
                text(t("edit.hour")).size(text_px(16.0)),
                text_input(&t("edit.hour_placeholder"), &self.schedule_hour)
                    .size(text_px(16.0))
                    .on_input(Message::ScheduleHourChange),
            ]
            .spacing(8)
            .width(FillPortion(1)),
            text(":").size(text_px(24.0)),
            column![
                text(t("edit.minute")).size(text_px(16.0)),
                text_input(&t("edit.minute_placeholder"), &self.schedule_minute)
                    .size(text_px(16.0))
                    .on_input(Message::ScheduleMinuteChange),
            ]
            .spacing(8)
            .width(FillPortion(1)),
        ]
        .spacing(10)
        .align_y(alignment::Vertical::Center);

        let dose_type_str = self
            .current_medication_id
            .as_deref()
            .and_then(|id| tracker.medications.iter().find(|m| m.id == id))
            .map(|m| format!("{}", m.dose_type))
            .unwrap_or_default();

        let mut dose_field = column![
            text(tr("edit.dose_with_unit", &[&dose_type_str])).size(text_px(16.0)),
            text_input(&t("edit.dose_placeholder"), &self.schedule_dose)
                .size(text_px(16.0))
                .on_input(Message::ScheduleDoseChange),
        ]
        .spacing(8);
        if let Some(err) = &self.schedule_error {
            dose_field = dose_field.push(text(err.clone()).size(text_px(13.0)).style(
                |theme: &Theme| iced::widget::text::Style {
                    color: Some(theme.extended_palette().danger.base.color),
                },
            ));
        }

        let interval_form: Element<'a, Message> = if interval_active {
            let period_label = match self.schedule_period_type {
                PeriodType::Daily => t("edit.every_days"),
                PeriodType::Weekly => t("edit.every_weeks"),
                PeriodType::Monthly => t("edit.every_months"),
                PeriodType::Hourly => t("edit.every_hours"),
            };
            column![
                column![
                    text(t("edit.repeats")).size(text_px(16.0)),
                    pick_list(
                        vec![PeriodType::Daily, PeriodType::Weekly, PeriodType::Monthly],
                        Some(self.schedule_period_type),
                        Message::SchedulePeriodTypeChange,
                    )
                    .text_size(text_px(16.0))
                    .width(Fill),
                ]
                .spacing(8),
                column![
                    text(period_label).size(text_px(16.0)),
                    text_input(
                        &t("edit.period_time_placeholder"),
                        &self.schedule_period_time
                    )
                    .size(text_px(16.0))
                    .on_input(Message::SchedulePeriodTimeChange),
                ]
                .spacing(8),
            ]
            .spacing(20)
            .into()
        } else {
            let days = [
                Weekday::Mon,
                Weekday::Tue,
                Weekday::Wed,
                Weekday::Thu,
                Weekday::Fri,
                Weekday::Sat,
                Weekday::Sun,
            ];
            let mut weekday_row = row![].spacing(6);
            for day in days {
                let label = weekday_min(day);
                let is_selected = self.selected_weekdays.contains(&day);
                weekday_row = weekday_row.push(
                    button(text(label).size(text_px(16.0)).center())
                        .style(style::time::button::weekday_button(is_selected))
                        .padding([10, 0])
                        .width(FillPortion(1))
                        .on_press(Message::ToggleWeekday(day)),
                );
            }
            weekday_row.into()
        };

        let save_btn = container(
            button(
                text(if is_editing {
                    t("edit.save_changes")
                } else {
                    t("edit.add_schedule")
                })
                .size(text_px(16.0)),
            )
            .style(style::time::button::add_button)
            .padding([15, 40])
            .on_press(Message::SaveSchedule),
        )
        .center_x(Fill);

        let form = scrollable(
            column![mode_toggle, time_row, dose_field, interval_form]
                .spacing(20)
                .width(Fill),
        )
        .spacing(10)
        .height(Fill);

        let content = column![header, form, save_btn]
            .spacing(20)
            .padding(30)
            .height(Fill);

        self.centered_panel(content.into())
    }

    fn stock_overlay<'a>(&self) -> Element<'a, Message> {
        let header = row![
            text(t("edit.update_stock"))
                .size(text_px(32.0))
                .width(Fill)
                .center(),
            button(button_with_icon!("icons/cross.png", 50, 10))
                .on_press(Message::BackToOptionsFromStock)
                .style(style::time::button::overlay_close_button),
        ]
        .align_y(alignment::Vertical::Center);

        let mut stock_field = column![
            text(t("edit.current_stock")).size(text_px(16.0)),
            text_input(&t("edit.current_stock_placeholder"), &self.stock_edit_input)
                .size(text_px(16.0))
                .on_input(Message::StockEditChange),
        ]
        .spacing(8);
        if let Some(err) = &self.stock_edit_error {
            stock_field = stock_field.push(text(err.clone()).size(text_px(13.0)).style(
                |theme: &Theme| iced::widget::text::Style {
                    color: Some(theme.extended_palette().danger.base.color),
                },
            ));
        }

        let save_btn = container(
            button(text(t("edit.save")).size(text_px(16.0)))
                .style(style::time::button::add_button)
                .padding([15, 60])
                .on_press(Message::SaveStock),
        )
        .center_x(Fill);

        let content = column![
            header,
            stock_field,
            container(column![]).height(Fill),
            save_btn,
        ]
        .spacing(20)
        .padding(30)
        .height(Fill);

        self.centered_panel(content.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::medication::medication::Medication;

    fn open_panel(medication: Medication) -> (MedicationEditPanel, MedicationTracker, String) {
        let id = medication.id.clone();
        let mut tracker = MedicationTracker::new();
        tracker.medications.push(medication);
        let mut panel = MedicationEditPanel::new();
        panel.open(id.clone(), &tracker);
        (panel, tracker, id)
    }

    #[test]
    fn old_medication_opens_with_unspecified_form() {
        let (panel, _, _) = open_panel(Medication::new("Old medicine".into(), 5.0));
        assert_eq!(panel.form, MedicationForm::Unspecified);
    }

    #[test]
    fn choosing_a_form_preselects_its_unit_and_can_be_overridden() {
        let (mut panel, mut tracker, _) = open_panel(Medication::new("Syrup".into(), 5.0));

        panel.update(
            &mut tracker,
            Message::FormChange(MedicationForm::OralLiquid),
        );
        assert_eq!(panel.dose_type, DoseType::Ml);

        panel.update(&mut tracker, Message::DoseTypeChange(DoseType::Tsp));
        assert_eq!(panel.dose_type, DoseType::Tsp);
        assert_eq!(panel.form, MedicationForm::OralLiquid);
    }

    #[test]
    fn saving_stores_form_and_resets_pill_dose_for_counted_items() {
        let mut medication = Medication::new("Vitamin".into(), 5.0);
        medication.pill_dose = 500.0;
        let (mut panel, mut tracker, _) = open_panel(medication);

        panel.update(&mut tracker, Message::FormChange(MedicationForm::Capsule));
        panel.update(&mut tracker, Message::SaveMedicationEdit);

        let saved = &tracker.medications[0];
        assert_eq!(saved.form, MedicationForm::Capsule);
        assert_eq!(saved.dose_type, DoseType::Piece);
        assert_eq!(saved.pill_dose, 1.0);
        assert!(panel.pending_save);
    }
}
