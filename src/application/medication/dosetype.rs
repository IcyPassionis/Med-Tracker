use crate::i18n::t;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Unit a dose is measured in.
///
/// The first four variants are the original on-disk names and must keep their
/// exact spelling: `data.json` stores them as plain strings ("Mg", "Mcg", "Ml",
/// "Unit"). New variants only ever get added; never rename or remove one.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DoseType {
    #[default]
    Mg,
    Mcg,
    Ml,
    /// Generic unit ("U", e.g. insulin or heparin). Not the same as `Iu`.
    Unit,
    G,
    Ng,
    L,
    /// International unit (vitamins, hormones). Kept apart from `Unit`.
    Iu,
    Meq,
    Mmol,
    Percent,
    Drop,
    Puff,
    Spray,
    Piece,
    Sachet,
    Patch,
    Suppository,
    Application,
    Tsp,
    Tbsp,
    Scoop,
}

impl DoseType {
    /// Every unit, common ("core") ones first, then the rest. Pickers use this order.
    pub const ALL: [DoseType; 22] = [
        DoseType::Mg,
        DoseType::Mcg,
        DoseType::G,
        DoseType::Ml,
        DoseType::Iu,
        DoseType::Unit,
        DoseType::Drop,
        DoseType::Puff,
        DoseType::Spray,
        DoseType::Piece,
        DoseType::Sachet,
        DoseType::Patch,
        DoseType::Suppository,
        DoseType::Ng,
        DoseType::L,
        DoseType::Meq,
        DoseType::Mmol,
        DoseType::Percent,
        DoseType::Application,
        DoseType::Tsp,
        DoseType::Tbsp,
        DoseType::Scoop,
    ];

    /// True when the dose unit is itself the thing kept in stock (tablets,
    /// sachets, patches, suppositories). Stock then counts those items directly,
    /// so "amount per piece" is meaningless and always 1.
    pub fn is_stock_item(self) -> bool {
        matches!(
            self,
            DoseType::Piece | DoseType::Sachet | DoseType::Patch | DoseType::Suppository
        )
    }

    /// Stable lowercase id used in translation keys (`unit.<id>.symbol`).
    pub fn id(self) -> &'static str {
        match self {
            DoseType::Mg => "mg",
            DoseType::Mcg => "mcg",
            DoseType::Ml => "ml",
            DoseType::Unit => "unit",
            DoseType::G => "g",
            DoseType::Ng => "ng",
            DoseType::L => "l",
            DoseType::Iu => "iu",
            DoseType::Meq => "meq",
            DoseType::Mmol => "mmol",
            DoseType::Percent => "percent",
            DoseType::Drop => "drop",
            DoseType::Puff => "puff",
            DoseType::Spray => "spray",
            DoseType::Piece => "piece",
            DoseType::Sachet => "sachet",
            DoseType::Patch => "patch",
            DoseType::Suppository => "suppository",
            DoseType::Application => "application",
            DoseType::Tsp => "tsp",
            DoseType::Tbsp => "tbsp",
            DoseType::Scoop => "scoop",
        }
    }

    pub fn symbol(self) -> String {
        t(&format!("unit.{}.symbol", self.id()))
    }

    pub fn name(self) -> String {
        t(&format!("unit.{}.name", self.id()))
    }

    /// Picker text, e.g. "mg (milligram)".
    pub fn label(self) -> String {
        let (symbol, name) = (self.symbol(), self.name());
        if symbol == name {
            return symbol;
        }
        crate::i18n::tr("unit.picker_label", &[&symbol, &name])
    }
}

/// Shown wherever a dose is printed, so this is the short symbol.
impl fmt::Display for DoseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_variant_names_deserialize_unchanged() {
        for (json, expected) in [
            ("\"Mg\"", DoseType::Mg),
            ("\"Mcg\"", DoseType::Mcg),
            ("\"Ml\"", DoseType::Ml),
            ("\"Unit\"", DoseType::Unit),
        ] {
            assert_eq!(serde_json::from_str::<DoseType>(json).unwrap(), expected);
            assert_eq!(serde_json::to_string(&expected).unwrap(), json);
        }
    }

    #[test]
    fn all_lists_every_unit_once_with_core_first() {
        let mut seen = Vec::new();
        for unit in DoseType::ALL {
            assert!(!seen.contains(&unit), "{unit:?} listed twice");
            seen.push(unit);
        }
        assert_eq!(DoseType::ALL.len(), 22);
        // Atlas's 13 core units come first (in this order), the other 9 after.
        assert_eq!(
            DoseType::ALL[..13],
            [
                DoseType::Mg,
                DoseType::Mcg,
                DoseType::G,
                DoseType::Ml,
                DoseType::Iu,
                DoseType::Unit,
                DoseType::Drop,
                DoseType::Puff,
                DoseType::Spray,
                DoseType::Piece,
                DoseType::Sachet,
                DoseType::Patch,
                DoseType::Suppository,
            ]
        );
        assert_eq!(DoseType::ALL[13], DoseType::Ng);
    }

    #[test]
    fn unit_and_iu_are_different_units() {
        assert_ne!(DoseType::Unit, DoseType::Iu);
        assert_eq!(DoseType::Unit.symbol(), "U");
        assert_eq!(DoseType::Iu.symbol(), "IU");
    }

    #[test]
    fn every_unit_has_english_symbol_and_name() {
        for unit in DoseType::ALL {
            let symbol_key = format!("unit.{}.symbol", unit.id());
            let name_key = format!("unit.{}.name", unit.id());
            assert_ne!(unit.symbol(), symbol_key, "missing {symbol_key}");
            assert_ne!(unit.name(), name_key, "missing {name_key}");
        }
    }

    #[test]
    fn only_countable_items_are_stock_items() {
        let items: Vec<DoseType> = DoseType::ALL
            .into_iter()
            .filter(|u| u.is_stock_item())
            .collect();
        assert_eq!(
            items,
            vec![
                DoseType::Piece,
                DoseType::Sachet,
                DoseType::Patch,
                DoseType::Suppository
            ]
        );
        assert!(!DoseType::Drop.is_stock_item());
    }
}
