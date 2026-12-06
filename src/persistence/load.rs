use crate::application::medication::occurrencestatus::OccurrenceStatus;
use crate::application::states::medicationtracker::MedicationTracker;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn load_tracker() -> Option<MedicationTracker> {
    load_tracker_from(&super::data_dir()?.join("data.json"))
}

fn load_tracker_from(path: &Path) -> Option<MedicationTracker> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(e) => {
            // A missing file is the normal first run: no backup and no warning.
            if path.exists() {
                eprintln!("Failed to read {}: {e}", path.display());
                warn_after_backup(path);
            }
            return None;
        }
    };
    match serde_json::from_str(&contents) {
        Ok(mut tracker) => {
            sanitize_tracker(&mut tracker);
            Some(tracker)
        }
        Err(e) => {
            eprintln!("Failed to parse {}: {e}", path.display());
            warn_after_backup(path);
            None
        }
    }
}

/// Copies a data file that exists but cannot be loaded to
/// `<path>.corrupt-<unix timestamp>` so the caller's fresh tracker cannot
/// overwrite the user's history. Copy failures are reported but never fatal.
pub(super) fn warn_after_backup(path: &Path) {
    match backup_corrupt_file(path) {
        Some(backup) => eprintln!(
            "{} was corrupt; backed up to {}",
            path.display(),
            backup.display()
        ),
        None => eprintln!(
            "{} was corrupt and could not be backed up; it will be overwritten on the next save",
            path.display()
        ),
    }
}

fn backup_corrupt_file(path: &Path) -> Option<PathBuf> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    let mut file_name = path.as_os_str().to_os_string();
    file_name.push(format!(".corrupt-{timestamp}"));
    let backup = PathBuf::from(file_name);
    match fs::copy(path, &backup) {
        Ok(_) => Some(backup),
        Err(e) => {
            eprintln!("Failed to copy {}: {e}", path.display());
            None
        }
    }
}

/// Corrects persisted values that would otherwise panic record generation or
/// poison the UI. NaN and negative values used to pass every comparison guard,
/// so invalid data loaded straight into the running application.
fn sanitize_tracker(tracker: &mut MedicationTracker) {
    // A date in the future (restored backup, clock moved back) would stop day
    // rollover and record generation until the calendar caught up. Generation
    // skips records that already exist, so starting over is safe.
    if tracker
        .last_generation_date
        .is_some_and(|date| date > chrono::Local::now().date_naive())
    {
        eprintln!("last_generation_date is in the future; reset");
        tracker.last_generation_date = None;
    }
    for medication in &mut tracker.medications {
        if !medication.stock.is_finite() || medication.stock < 0.0 {
            eprintln!(
                "Medication {} had invalid stock {}; reset to 0",
                medication.id, medication.stock
            );
            medication.stock = 0.0;
        }
        if !medication.pill_dose.is_finite() || medication.pill_dose <= 0.0 {
            eprintln!(
                "Medication {} had invalid pill_dose {}; reset to 1",
                medication.id, medication.pill_dose
            );
            medication.pill_dose = 1.0;
        }
        for schedule in &mut medication.schedules {
            if schedule.time[0] > 23 || schedule.time[1] > 59 {
                eprintln!(
                    "Schedule {} of medication {} had invalid time {:02}:{:02}; clamped to {:02}:{:02}",
                    schedule.id,
                    medication.id,
                    schedule.time[0],
                    schedule.time[1],
                    schedule.time[0].min(23),
                    schedule.time[1].min(59)
                );
                schedule.time[0] = schedule.time[0].min(23);
                schedule.time[1] = schedule.time[1].min(59);
            }
            if schedule.period_time == 0 {
                // Weekday schedules never use period_time; fix silently for them
                // and only warn for interval schedules where 0 would freeze generation.
                if schedule.period_type.is_some() {
                    eprintln!(
                        "Schedule {} of medication {} had period_time 0; reset to 1",
                        schedule.id, medication.id
                    );
                }
                schedule.period_time = 1;
            }
            if matches!(&schedule.week_day, Some(days) if days.is_empty()) {
                eprintln!(
                    "Schedule {} of medication {} had an empty week_day list; treated as every day",
                    schedule.id, medication.id
                );
                schedule.week_day = None;
            }
            if !schedule.dose.is_finite() || schedule.dose <= 0.0 {
                eprintln!(
                    "Schedule {} of medication {} had invalid dose {}; reset to 1",
                    schedule.id, medication.id, schedule.dose
                );
                schedule.dose = 1.0;
            }
        }

        // Stale pills_deducted on non-Taken records (legacy data) would be
        // refunded by a later restore_stock, minting pills from nothing.
        for record in &mut tracker.records {
            if record.pills_deducted > 0.0
                && !matches!(record.occurrence_status, OccurrenceStatus::Taken { .. })
            {
                eprintln!(
                    "Record {} had pills_deducted {} while not taken; reset to 0",
                    record.id, record.pills_deducted
                );
                record.pills_deducted = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::medication::{
        dosetype::DoseType, medication::Medication, medicationform::MedicationForm,
        periodtype::PeriodType, schedule::Schedule,
    };

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("med-tracker-load-{label}-{nanos}"))
    }

    #[test]
    fn missing_data_file_is_a_normal_first_run() {
        let dir = temp_dir("missing");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("data.json");

        assert!(load_tracker_from(&path).is_none());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn corrupt_data_is_backed_up_and_not_loaded() {
        let dir = temp_dir("corrupt");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("data.json");
        let corrupt = r#"{"records": [{"id": "x"}], "medications": ["#;
        fs::write(&path, corrupt).unwrap();

        assert!(load_tracker_from(&path).is_none());

        let backups: Vec<PathBuf> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("data.json.corrupt-"))
            })
            .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(fs::read_to_string(&backups[0]).unwrap(), corrupt);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn sanitize_corrects_values_that_break_generation() {
        let mut medication = Medication::new("Test".to_string(), f32::NAN);
        medication.pill_dose = -2.0;
        let mut schedule = Schedule::new([25, 70], Some(PeriodType::Daily), 0, f32::NAN);
        schedule.week_day = Some(Vec::new());
        medication.schedules.push(schedule);

        let mut tracker = MedicationTracker::new();
        tracker.medications.push(medication);
        sanitize_tracker(&mut tracker);

        let medication = &tracker.medications[0];
        assert_eq!(medication.stock, 0.0);
        assert_eq!(medication.pill_dose, 1.0);
        let schedule = &medication.schedules[0];
        assert_eq!(schedule.time, [23, 59]);
        assert_eq!(schedule.period_time, 1);
        assert!(schedule.week_day.is_none());
        assert_eq!(schedule.dose, 1.0);
    }

    #[test]
    fn older_data_missing_new_fields_still_loads() {
        let dir = temp_dir("legacy");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("data.json");
        fs::write(
            &path,
            r#"{
                "records": [],
                "medications": [
                    {
                        "id": "med-1",
                        "name": "Legacy",
                        "created_at": "2025-01-01T08:00:00Z",
                        "schedules": [{ "id": "sched-1", "time": [8, 0] }]
                    }
                ],
                "last_generation_date": null
            }"#,
        )
        .unwrap();

        let tracker = load_tracker_from(&path).expect("legacy data should still load");
        let medication = &tracker.medications[0];
        assert_eq!(medication.stock, 0.0);
        assert_eq!(medication.pill_dose, 1.0);
        let schedule = &medication.schedules[0];
        assert_eq!(schedule.time, [8, 0]);
        assert_eq!(schedule.period_time, 1);
        assert_eq!(schedule.dose, 1.0);
        assert!(schedule.week_day.is_none());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn old_format_file_with_original_units_loads_with_unspecified_form() {
        let dir = temp_dir("old-units");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("data.json");
        // Exactly the shape written before forms and the new units existed.
        fs::write(
            &path,
            r#"{
                "records": [
                    {
                        "id": "rec-1",
                        "medication_id": "",
                        "schedule_id": "",
                        "time": "2025-01-01T08:00:00Z",
                        "occurrence_status": "Pending",
                        "one_time": {"name": "One-off", "dose": 2.5, "dose_type": "Ml"}
                    }
                ],
                "medications": [
                    {"id": "m-mg", "name": "A", "stock": 10.0, "pill_dose": 500.0,
                     "dose_type": "Mg", "created_at": "2025-01-01T08:00:00Z"},
                    {"id": "m-mcg", "name": "B", "dose_type": "Mcg",
                     "created_at": "2025-01-01T08:00:00Z"},
                    {"id": "m-ml", "name": "C", "dose_type": "Ml",
                     "created_at": "2025-01-01T08:00:00Z"},
                    {"id": "m-unit", "name": "D", "dose_type": "Unit",
                     "created_at": "2025-01-01T08:00:00Z"}
                ],
                "last_generation_date": null
            }"#,
        )
        .unwrap();

        let tracker = load_tracker_from(&path).expect("old-format data must load");
        let units: Vec<DoseType> = tracker.medications.iter().map(|m| m.dose_type).collect();
        assert_eq!(
            units,
            vec![DoseType::Mg, DoseType::Mcg, DoseType::Ml, DoseType::Unit]
        );
        assert!(
            tracker
                .medications
                .iter()
                .all(|m| m.form == MedicationForm::Unspecified)
        );
        assert_eq!(tracker.medications[0].pill_dose, 500.0);
        assert_eq!(
            tracker.records[0].one_time.as_ref().unwrap().dose_type,
            DoseType::Ml
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn new_units_and_forms_survive_a_save_and_load_round_trip() {
        let mut tracker = MedicationTracker::new();
        let mut medication = Medication::new("Inhaler".to_string(), 2.0);
        medication.dose_type = DoseType::Puff;
        medication.form = MedicationForm::Inhaler;
        tracker.medications.push(medication);
        let mut insulin = Medication::new("Insulin".to_string(), 1.0);
        insulin.dose_type = DoseType::Iu;
        insulin.form = MedicationForm::Injection;
        tracker.medications.push(insulin);

        let json = serde_json::to_string(&tracker).unwrap();
        let loaded: MedicationTracker = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.medications[0].dose_type, DoseType::Puff);
        assert_eq!(loaded.medications[0].form, MedicationForm::Inhaler);
        assert_eq!(loaded.medications[1].dose_type, DoseType::Iu);
        assert_eq!(loaded.medications[1].form, MedicationForm::Injection);
    }

    #[test]
    fn future_generation_date_is_reset_so_the_day_rollover_runs() {
        let mut tracker = MedicationTracker::new();
        let today = chrono::Local::now().date_naive();
        tracker.last_generation_date = Some(today + chrono::Days::new(30));
        sanitize_tracker(&mut tracker);
        assert_eq!(tracker.last_generation_date, None);

        tracker.last_generation_date = Some(today);
        sanitize_tracker(&mut tracker);
        assert_eq!(tracker.last_generation_date, Some(today));
    }
}
