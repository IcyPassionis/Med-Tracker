use crate::application::medication::medicationform::MedicationForm;
use crate::ui::scale::text_px;
use crate::ui::style::medications::button::form_tile_button;
use iced::Length::Fill;
use iced::widget::text::{LineHeight, Wrapping};
use iced::widget::{Column, Image, button, column, row, text};
use iced::{ContentFit, Element, alignment};

const COLUMNS: usize = 5;
const TILE_HEIGHT: f32 = 46.0;
const ICON_SIZE: f32 = 24.0;
const COLUMN_GAP: f32 = 8.0;
const ROW_GAP: f32 = 5.0;

/// 5-column grid of form tiles (icon over short label). Tiles share the row
/// width (about 104 px in the form overlay) so a scrollbar never clips the last
/// column. Single select;
/// pressing the selected tile keeps it selected.
pub fn form_tile_picker<'a, M: Clone + 'a>(
    selected: MedicationForm,
    on_change: impl Fn(MedicationForm) -> M + 'a,
) -> Element<'a, M> {
    let mut grid: Column<'a, M> = column![].spacing(ROW_GAP).width(Fill);
    for chunk in MedicationForm::ALL.chunks(COLUMNS) {
        let mut tiles = row![].spacing(COLUMN_GAP).width(Fill);
        for &form in chunk {
            tiles = tiles.push(form_tile(form, form == selected, on_change(form)));
        }
        grid = grid.push(tiles);
    }
    grid.into()
}

fn form_tile<'a, M: Clone + 'a>(
    form: MedicationForm,
    is_selected: bool,
    message: M,
) -> Element<'a, M> {
    let content = column![
        Image::new(form.icon_path())
            .content_fit(ContentFit::Cover)
            .width(ICON_SIZE)
            .height(ICON_SIZE),
        text(form.short_label())
            .size(text_px(13.0))
            .wrapping(Wrapping::None)
            .line_height(LineHeight::Relative(1.0)),
    ]
    .spacing(3)
    .width(Fill)
    .align_x(alignment::Horizontal::Center);

    button(content)
        .width(Fill)
        .height(TILE_HEIGHT)
        .padding([3, 0])
        .style(form_tile_button(is_selected))
        .on_press(message)
        .into()
}
