use crate::i18n::t;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub enum PeriodType {
    Hourly,
    Daily,
    Weekly,
    Monthly,
}

impl fmt::Display for PeriodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PeriodType::Hourly => write!(f, "{}", t("period.hourly")),
            PeriodType::Daily => write!(f, "{}", t("period.daily")),
            PeriodType::Weekly => write!(f, "{}", t("period.weekly")),
            PeriodType::Monthly => write!(f, "{}", t("period.monthly")),
        }
    }
}
