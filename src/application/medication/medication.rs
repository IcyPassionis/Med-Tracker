use chrono::{DateTime, Local, Utc};

use crate::application::medication::dosetype::DoseType;
use crate::application::medication::medicationform::MedicationForm;
use crate::application::medication::schedule::Schedule;
use crate::i18n::t;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Medication {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub stock: f32,
    #[serde(default = "default_pill_dose")]
    pub pill_dose: f32,
    #[serde(default)]
    pub dose_type: DoseType,
    /// Missing in files written before forms existed; loads as `Unspecified`.
    #[serde(default)]
    pub form: MedicationForm,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub schedules: Vec<Schedule>,
    #[serde(default)]
    pub is_archived: bool,
}

fn default_pill_dose() -> f32 {
    1.0
}

impl Medication {
    pub fn new(name: String, stock: f32) -> Self {
        Medication {
            name,
            id: uuid::Uuid::new_v4().to_string(),
            stock,
            pill_dose: 1.0,
            dose_type: DoseType::Mg,
            form: MedicationForm::Unspecified,
            created_at: Local::now().to_utc(),
            schedules: Vec::new(),
            is_archived: false,
        }
    }

    /// Dose-unit amount that one unit of stock represents.
    ///
    /// Stock counts pieces (tablets, bottles, canisters). `pill_dose` says how
    /// much of the dose unit one piece holds. When the dose unit is itself the
    /// countable item (piece, sachet, patch, suppository) one stock unit is one
    /// dose unit by definition, so a leftover `pill_dose` (for example 500 from
    /// before the unit was switched from mg) must not be applied.
    pub fn effective_pill_dose(&self) -> f32 {
        if self.dose_type.is_stock_item() {
            1.0
        } else {
            self.pill_dose
        }
    }

    /// Label for the stock number. Stock is in dose units only when one piece
    /// holds exactly one dose unit; otherwise it counts pieces.
    pub fn stock_unit_label(&self) -> String {
        let per_piece = self.effective_pill_dose();
        if (per_piece - 1.0).abs() < f32::EPSILON {
            self.dose_type.symbol()
        } else {
            t("stock.pieces")
        }
    }
}
