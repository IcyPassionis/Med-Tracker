use crate::application::medication::dosetype::DoseType;
use crate::i18n::t;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Physical form of a medication. Medications saved before this field existed
/// load as `Unspecified`; nothing is guessed for them.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MedicationForm {
    #[default]
    Unspecified,
    Tablet,
    Capsule,
    OralLiquid,
    Drops,
    EyeDrops,
    Injection,
    Inhaler,
    NasalSpray,
    Topical,
    Patch,
    Suppository,
    PowderSachet,
    EffervescentTablet,
    Lozenge,
}

impl MedicationForm {
    /// Picker order: "not specified" first, then the real forms.
    pub const ALL: [MedicationForm; 15] = [
        MedicationForm::Unspecified,
        MedicationForm::Tablet,
        MedicationForm::Capsule,
        MedicationForm::OralLiquid,
        MedicationForm::Drops,
        MedicationForm::EyeDrops,
        MedicationForm::Injection,
        MedicationForm::Inhaler,
        MedicationForm::NasalSpray,
        MedicationForm::Topical,
        MedicationForm::Patch,
        MedicationForm::Suppository,
        MedicationForm::PowderSachet,
        MedicationForm::EffervescentTablet,
        MedicationForm::Lozenge,
    ];

    /// Stable lowercase id used in translation keys (`form.<id>`).
    pub fn id(self) -> &'static str {
        match self {
            MedicationForm::Unspecified => "unspecified",
            MedicationForm::Tablet => "tablet",
            MedicationForm::Capsule => "capsule",
            MedicationForm::OralLiquid => "oral_liquid",
            MedicationForm::Drops => "drops",
            MedicationForm::EyeDrops => "eye_drops",
            MedicationForm::Injection => "injection",
            MedicationForm::Inhaler => "inhaler",
            MedicationForm::NasalSpray => "nasal_spray",
            MedicationForm::Topical => "topical",
            MedicationForm::Patch => "patch",
            MedicationForm::Suppository => "suppository",
            MedicationForm::PowderSachet => "powder_sachet",
            MedicationForm::EffervescentTablet => "effervescent_tablet",
            MedicationForm::Lozenge => "lozenge",
        }
    }

    /// Units that make sense for this form, most likely first.
    pub fn default_units(self) -> &'static [DoseType] {
        match self {
            MedicationForm::Unspecified => &[],
            MedicationForm::Tablet
            | MedicationForm::Capsule
            | MedicationForm::EffervescentTablet
            | MedicationForm::Lozenge => &[DoseType::Piece],
            MedicationForm::OralLiquid => &[DoseType::Ml, DoseType::Scoop],
            MedicationForm::Drops | MedicationForm::EyeDrops => &[DoseType::Drop],
            MedicationForm::Injection => &[DoseType::Ml, DoseType::Unit, DoseType::Iu],
            MedicationForm::Inhaler => &[DoseType::Puff],
            MedicationForm::NasalSpray => &[DoseType::Spray],
            MedicationForm::Topical => &[DoseType::Application],
            MedicationForm::Patch => &[DoseType::Patch],
            MedicationForm::Suppository => &[DoseType::Suppository],
            MedicationForm::PowderSachet => &[DoseType::Sachet],
        }
    }

    /// Unit pre-selected when the user picks this form. `None` for `Unspecified`.
    pub fn default_unit(self) -> Option<DoseType> {
        self.default_units().first().copied()
    }

    /// Icon asset for this form. `Unspecified` keeps the generic pill icon.
    pub fn icon_path(self) -> &'static str {
        match self {
            MedicationForm::Unspecified => "icons/pill.png",
            MedicationForm::Tablet => "icons/form-tablet.png",
            MedicationForm::Capsule => "icons/form-capsule.png",
            MedicationForm::OralLiquid => "icons/form-oral_liquid.png",
            MedicationForm::Drops => "icons/form-drops.png",
            MedicationForm::EyeDrops => "icons/form-eye_drops.png",
            MedicationForm::Injection => "icons/form-injection.png",
            MedicationForm::Inhaler => "icons/form-inhaler.png",
            MedicationForm::NasalSpray => "icons/form-nasal_spray.png",
            MedicationForm::Topical => "icons/form-topical.png",
            MedicationForm::Patch => "icons/form-patch.png",
            MedicationForm::Suppository => "icons/form-suppository.png",
            MedicationForm::PowderSachet => "icons/form-powder_sachet.png",
            MedicationForm::EffervescentTablet => "icons/form-effervescent_tablet.png",
            MedicationForm::Lozenge => "icons/form-lozenge.png",
        }
    }

    /// Short caption for picker tiles; falls back to the long label when a
    /// language has no `form.<id>.short` entry.
    pub fn short_label(self) -> String {
        let key = format!("form.{}.short", self.id());
        let short = t(&key);
        if short == key { self.label() } else { short }
    }

    pub fn label(self) -> String {
        t(&format!("form.{}", self.id()))
    }
}

impl fmt::Display for MedicationForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_form_is_unspecified_with_no_default_unit() {
        assert_eq!(MedicationForm::default(), MedicationForm::Unspecified);
        assert_eq!(MedicationForm::Unspecified.default_unit(), None);
    }

    #[test]
    fn each_form_pre_selects_its_default_unit() {
        let expected = [
            (MedicationForm::Tablet, DoseType::Piece),
            (MedicationForm::Capsule, DoseType::Piece),
            (MedicationForm::OralLiquid, DoseType::Ml),
            (MedicationForm::Drops, DoseType::Drop),
            (MedicationForm::EyeDrops, DoseType::Drop),
            (MedicationForm::Injection, DoseType::Ml),
            (MedicationForm::Inhaler, DoseType::Puff),
            (MedicationForm::NasalSpray, DoseType::Spray),
            (MedicationForm::Topical, DoseType::Application),
            (MedicationForm::Patch, DoseType::Patch),
            (MedicationForm::Suppository, DoseType::Suppository),
            (MedicationForm::PowderSachet, DoseType::Sachet),
            (MedicationForm::EffervescentTablet, DoseType::Piece),
            (MedicationForm::Lozenge, DoseType::Piece),
        ];
        assert_eq!(expected.len(), 14);
        for (form, unit) in expected {
            assert_eq!(form.default_unit(), Some(unit), "{form:?}");
        }
        assert!(
            MedicationForm::Injection
                .default_units()
                .contains(&DoseType::Iu)
        );
    }

    #[test]
    fn all_lists_every_form_once_and_has_english_labels() {
        let mut seen = Vec::new();
        for form in MedicationForm::ALL {
            assert!(!seen.contains(&form));
            seen.push(form);
            let key = format!("form.{}", form.id());
            assert_ne!(form.label(), key, "missing {key}");
        }
    }

    #[test]
    fn every_form_has_an_icon_file() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for form in MedicationForm::ALL {
            assert!(root.join(form.icon_path()).is_file(), "{form:?}");
        }
        assert_eq!(MedicationForm::Unspecified.icon_path(), "icons/pill.png");
    }

    #[test]
    fn short_label_falls_back_to_the_long_label() {
        assert_eq!(MedicationForm::OralLiquid.short_label(), "Syrup");
        assert_eq!(
            MedicationForm::Unspecified.short_label(),
            MedicationForm::Unspecified.label()
        );
    }

    #[test]
    fn serde_names_are_the_variant_names() {
        assert_eq!(
            serde_json::to_string(&MedicationForm::NasalSpray).unwrap(),
            "\"NasalSpray\""
        );
        assert_eq!(
            serde_json::from_str::<MedicationForm>("\"Unspecified\"").unwrap(),
            MedicationForm::Unspecified
        );
    }
}
