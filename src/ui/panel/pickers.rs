use crate::application::medication::dosetype::DoseType;
use crate::ui::scale::text_px;
use iced::Length::Fill;
use iced::widget::pick_list;
use iced::{Element, Theme};
use std::fmt;

/// Picker row for a unit: "mg (milligram)". Wraps `DoseType` because its own
/// `Display` is the short symbol used inside dose text.
#[derive(Clone, Copy, PartialEq)]
struct UnitChoice(DoseType);

impl fmt::Display for UnitChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.label())
    }
}

/// Plain text unit picker: core units first, then the rest (`DoseType::ALL` order).
pub fn dose_type_picker<'a, M: Clone + 'a>(
    selected: DoseType,
    on_change: impl Fn(DoseType) -> M + 'a,
) -> Element<'a, M, Theme> {
    let options: Vec<UnitChoice> = DoseType::ALL.iter().copied().map(UnitChoice).collect();
    pick_list(options, Some(UnitChoice(selected)), move |choice| {
        on_change(choice.0)
    })
    .text_size(text_px(16.0))
    .width(Fill)
    .into()
}
