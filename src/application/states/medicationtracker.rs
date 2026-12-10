use chrono::{DateTime, Duration, Local, NaiveDate, Utc};

use crate::application::medication::{
    dosetype::DoseType, medication::Medication, occurrencestatus::OccurrenceStatus, record::Record,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct MedicationTracker {
    pub records: Vec<Record>,
    pub medications: Vec<Medication>,
    pub last_generation_date: Option<NaiveDate>,
}
impl MedicationTracker {
    pub fn new() -> Self {
        MedicationTracker {
            records: Vec::new(),
            medications: Vec::new(),
            last_generation_date: None,
        }
    }
    pub fn insert_one_time_record(
        &mut self,
        name: String,
        dose: f32,
        dose_type: DoseType,
        time: DateTime<Utc>,
        source_medication_id: Option<String>,
    ) -> String {
        let record = Record::new_one_time(name, dose, dose_type, time, source_medication_id);
        let record_id = record.id.clone();
        self.records.push(record);
        record_id
    }

    pub fn delete_one_time_record(&mut self, record_id: &str) -> bool {
        let Some(index) = self
            .records
            .iter()
            .position(|record| record.id == record_id && record.is_one_time())
        else {
            return false;
        };

        // A taken dose drew from stock; give it back before the record goes.
        self.restore_stock(record_id);
        self.records.remove(index);
        true
    }

    /// Removes auto-generated, untouched records scheduled strictly after today
    /// for one medication. History (past records, taken/skipped/missed records)
    /// and manually rescheduled records are kept. Today's records are kept.
    pub fn remove_future_empty_records(&mut self, medication_id: &str) -> usize {
        let today = Local::now().date_naive();
        let before = self.records.len();
        self.records.retain(|record| {
            !(record.medication_id == medication_id
                && record.time.with_timezone(&Local).date_naive() > today
                && matches!(record.occurrence_status, OccurrenceStatus::Pending)
                && !record.rescheduled)
        });
        before - self.records.len()
    }

    pub fn toggle_muted(&mut self, record_id: &str) {
        if let Some(record) = self.records.iter_mut().find(|r| r.id == record_id) {
            record.is_muted = !record.is_muted;
        }
    }

    pub fn clear_mute(&mut self, record_id: &str) {
        if let Some(record) = self.records.iter_mut().find(|r| r.id == record_id) {
            record.is_muted = false;
        }
    }

    fn deduct_stock(&mut self, record_id: &str) {
        let record = match self.records.iter().position(|r| r.id == record_id) {
            Some(idx) => idx,
            None => return,
        };
        // Guard against double deduction (take, take again without un-take).
        if self.records[record].pills_deducted > 0.0 {
            return;
        }
        // Dose in the medication's own unit, and the medication it draws from.
        let (medication_id, dose) = if let Some(data) = &self.records[record].one_time {
            match &data.source_medication_id {
                Some(id) => (id.clone(), data.dose),
                None => return,
            }
        } else {
            let medication_id = self.records[record].medication_id.clone();
            let schedule_id = self.records[record].schedule_id.clone();
            let dose = self
                .medications
                .iter()
                .find(|m| m.id == medication_id)
                .and_then(|m| m.schedules.iter().find(|s| s.id == schedule_id))
                .map(|s| s.dose);
            match dose {
                Some(dose) => (medication_id, dose),
                None => return,
            }
        };
        let medication = match self.medications.iter().position(|m| m.id == medication_id) {
            Some(idx) => idx,
            None => return,
        };
        let pill_dose = self.medications[medication].effective_pill_dose();
        if pill_dose <= 0.0 || !dose.is_finite() || dose <= 0.0 {
            return;
        }
        let pills_deducted = dose / pill_dose;
        // Only the pills actually removed from stock may be recorded; otherwise
        // un-taking would restore more than was deducted and create stock.
        let deducted = pills_deducted.min(self.medications[medication].stock.max(0.0));
        self.medications[medication].stock =
            (self.medications[medication].stock - deducted).max(0.0);
        self.records[record].pills_deducted = deducted;
    }

    fn restore_stock(&mut self, record_id: &str) {
        let record = match self.records.iter().position(|r| r.id == record_id) {
            Some(idx) => idx,
            None => return,
        };
        let pills_deducted = self.records[record].pills_deducted;
        if pills_deducted <= 0.0 {
            return;
        }
        let medication_id = match &self.records[record].one_time {
            Some(data) => match &data.source_medication_id {
                Some(id) => id.clone(),
                None => return,
            },
            None => self.records[record].medication_id.clone(),
        };
        let medication = match self.medications.iter().position(|m| m.id == medication_id) {
            Some(idx) => idx,
            None => return,
        };
        self.medications[medication].stock += pills_deducted;
        self.records[record].pills_deducted = 0.0;
    }

    pub fn mark_as_taken(&mut self, record_id: &str) {
        let is_taken = match self.records.iter().find(|r| r.id == record_id) {
            Some(r) => matches!(r.occurrence_status, OccurrenceStatus::Taken { .. }),
            None => return,
        };

        if is_taken {
            self.restore_stock(record_id);
            if let Some(record) = self.records.iter_mut().find(|r| r.id == record_id) {
                record.occurrence_status = OccurrenceStatus::Pending;
                record.is_muted = false;
            }
        } else {
            if let Some(record) = self.records.iter_mut().find(|r| r.id == record_id) {
                record.occurrence_status = OccurrenceStatus::Taken {
                    taken_at: Utc::now(),
                };
                record.is_muted = false;
            }
            self.deduct_stock(record_id);
        }
    }

    pub fn mark_as_taken_at(&mut self, record_id: &str, taken_at: DateTime<Utc>) {
        let is_taken = match self.records.iter().find(|r| r.id == record_id) {
            Some(r) => matches!(r.occurrence_status, OccurrenceStatus::Taken { .. }),
            None => return,
        };

        if is_taken {
            self.restore_stock(record_id);
            if let Some(record) = self.records.iter_mut().find(|r| r.id == record_id) {
                record.occurrence_status = OccurrenceStatus::Pending;
                record.is_muted = false;
            }
        } else {
            if let Some(record) = self.records.iter_mut().find(|r| r.id == record_id) {
                record.occurrence_status = OccurrenceStatus::Taken { taken_at };
                record.is_muted = false;
            }
            self.deduct_stock(record_id);
        }
    }
    pub fn mark_as_skipped(&mut self, record_id: &str) {
        let is_taken = match self.records.iter().find(|r| r.id == record_id) {
            Some(r) => matches!(r.occurrence_status, OccurrenceStatus::Taken { .. }),
            None => return,
        };
        if is_taken {
            self.restore_stock(record_id);
        }
        if let Some(record) = self.records.iter_mut().find(|r| r.id == record_id) {
            if matches!(record.occurrence_status, OccurrenceStatus::Skipped { .. }) {
                record.occurrence_status = OccurrenceStatus::Pending;
            } else {
                record.occurrence_status = OccurrenceStatus::Skipped { reason: None };
            }
            record.is_muted = false;
        }
    }
    pub fn mark_as_missed(&mut self, record_id: &str) {
        let Some(record) = self.records.iter().find(|r| r.id == record_id) else {
            return;
        };
        if record.is_one_time() || matches!(record.occurrence_status, OccurrenceStatus::Missed) {
            return;
        }
        // A taken record already deducted its pills; restore them so a later
        // mark_as_taken does not deduct the same dose twice.
        if matches!(record.occurrence_status, OccurrenceStatus::Taken { .. }) {
            self.restore_stock(record_id);
        }
        if let Some(record) = self.records.iter_mut().find(|r| r.id == record_id) {
            record.occurrence_status = OccurrenceStatus::Missed;
            record.is_muted = false;
        }
    }

    pub fn reschedule_record(&mut self, record_id: &str, new_time: DateTime<Utc>) {
        let is_taken = match self.records.iter().find(|r| r.id == record_id) {
            Some(r) => matches!(r.occurrence_status, OccurrenceStatus::Taken { .. }),
            None => return,
        };
        if is_taken {
            self.restore_stock(record_id);
        }
        if let Some(record) = self.records.iter_mut().find(|r| r.id == record_id) {
            record.time = new_time;
            record.rescheduled = true;
            record.occurrence_status = OccurrenceStatus::Pending;
            record.is_muted = false;
        }
    }

    pub fn refill_stock(&mut self, medication_id: &str, pills: f32) {
        // NaN/inf would poison stock permanently: NaN comparisons are false, so
        // later guards pass, and serde_json cannot serialize it.
        if !pills.is_finite() || pills <= 0.0 {
            return;
        }
        if let Some(med) = self.medications.iter_mut().find(|m| m.id == medication_id) {
            med.stock += pills;
        }
    }

    pub fn days_left(&self, medication_id: &str) -> Option<u32> {
        const PROJECTION_DAYS: f32 = 28.0;
        let med = self.medications.iter().find(|m| m.id == medication_id)?;
        let pill_dose = med.effective_pill_dose();
        if med.stock <= 0.0 || pill_dose <= 0.0 {
            return None;
        }
        let now = Utc::now();
        let horizon = now + Duration::days(PROJECTION_DAYS as i64);
        let mut total_pills = 0.0;
        for record in &self.records {
            if record.is_one_time()
                || record.medication_id != medication_id
                || record.time < now
                || record.time > horizon
                || !matches!(record.occurrence_status, OccurrenceStatus::Pending)
            {
                continue;
            }
            let Some(schedule) = med.schedules.iter().find(|s| s.id == record.schedule_id) else {
                continue;
            };
            total_pills += schedule.dose / pill_dose;
        }
        let daily_usage = total_pills / PROJECTION_DAYS;
        if daily_usage <= 0.0 {
            return None;
        }
        Some((med.stock / daily_usage).round() as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::medication::dosetype::DoseType;
    use chrono::Utc;

    #[test]
    fn one_time_record_does_not_change_stock_or_become_missed() {
        let mut tracker = MedicationTracker::new();
        tracker
            .medications
            .push(Medication::new("Regular".into(), 10.0));
        let record_id = tracker.insert_one_time_record(
            "Extra dose".into(),
            4.0,
            DoseType::Unit,
            Utc::now(),
            None,
        );

        tracker.mark_as_taken(&record_id);
        let record = tracker.records.iter().find(|r| r.id == record_id).unwrap();
        assert!(matches!(
            record.occurrence_status,
            OccurrenceStatus::Taken { .. }
        ));
        assert_eq!(record.pills_deducted, 0.0);
        assert_eq!(tracker.medications[0].stock, 10.0);

        tracker.mark_as_taken(&record_id);
        tracker.mark_as_missed(&record_id);
        let record = tracker.records.iter().find(|r| r.id == record_id).unwrap();
        assert!(matches!(
            record.occurrence_status,
            OccurrenceStatus::Pending
        ));
    }

    #[test]
    fn deleting_one_time_record_removes_only_that_record() {
        let mut tracker = MedicationTracker::new();
        let first =
            tracker.insert_one_time_record("First".into(), 1.0, DoseType::Mg, Utc::now(), None);
        let second =
            tracker.insert_one_time_record("Second".into(), 2.0, DoseType::Mg, Utc::now(), None);

        assert!(tracker.delete_one_time_record(&first));
        assert!(!tracker.records.iter().any(|r| r.id == first));
        assert!(tracker.records.iter().any(|r| r.id == second));
        assert!(!tracker.delete_one_time_record(&first));
    }

    #[test]
    fn one_time_delete_path_cannot_remove_regular_records() {
        let mut tracker = MedicationTracker::new();
        let record = Record::new("medication-id".into(), "schedule-id".into(), Utc::now());
        let record_id = record.id.clone();
        tracker.records.push(record);

        assert!(!tracker.delete_one_time_record(&record_id));
        assert!(tracker.records.iter().any(|r| r.id == record_id));
    }

    #[test]
    fn one_time_record_is_ignored_by_days_left_projection() {
        let mut tracker = MedicationTracker::new();
        let mut medication = Medication::new("Regular".into(), 10.0);
        let mut schedule = crate::application::medication::schedule::Schedule::new(
            [12, 0],
            Some(crate::application::medication::periodtype::PeriodType::Daily),
            1,
            1.0,
        );
        schedule.id = "schedule-id".into();
        medication.schedules.push(schedule);
        let medication_id = medication.id.clone();
        tracker.medications.push(medication);
        tracker.records.push(Record::new(
            medication_id.clone(),
            "schedule-id".into(),
            Utc::now() + Duration::hours(1),
        ));
        tracker.insert_one_time_record(
            "Large one-time dose".into(),
            100.0,
            DoseType::Mg,
            Utc::now() + Duration::hours(1),
            None,
        );

        assert_eq!(tracker.days_left(&medication_id), Some(280));
    }

    #[test]
    fn mute_toggle_targets_one_record_and_actions_clear_it() {
        let mut tracker = MedicationTracker::new();
        let first =
            tracker.insert_one_time_record("First".into(), 1.0, DoseType::Mg, Utc::now(), None);
        let second =
            tracker.insert_one_time_record("Second".into(), 1.0, DoseType::Mg, Utc::now(), None);

        tracker.toggle_muted(&first);

        assert!(
            tracker
                .records
                .iter()
                .find(|r| r.id == first)
                .unwrap()
                .is_muted
        );
        assert!(
            !tracker
                .records
                .iter()
                .find(|r| r.id == second)
                .unwrap()
                .is_muted
        );

        tracker.mark_as_taken(&first);

        assert!(
            !tracker
                .records
                .iter()
                .find(|r| r.id == first)
                .unwrap()
                .is_muted
        );
    }

    #[test]
    fn archive_cleanup_removes_only_empty_future_records() {
        let mut tracker = MedicationTracker::new();
        let medication = Medication::new("Archived".into(), 10.0);
        let medication_id = medication.id.clone();
        tracker.medications.push(medication);
        let other_medication = Medication::new("Other".into(), 10.0);
        let other_id = other_medication.id.clone();
        tracker.medications.push(other_medication);

        let future = Utc::now() + Duration::days(2);
        let past = Utc::now() - Duration::days(1);

        let today_pending = Record::new(medication_id.clone(), "s1".into(), Utc::now());
        let future_pending = Record::new(medication_id.clone(), "s1".into(), future);
        let mut future_rescheduled = Record::new(medication_id.clone(), "s1".into(), future);
        future_rescheduled.rescheduled = true;
        let mut future_taken = Record::new(medication_id.clone(), "s1".into(), future);
        future_taken.occurrence_status = OccurrenceStatus::Taken {
            taken_at: Utc::now(),
        };
        let past_pending = Record::new(medication_id.clone(), "s1".into(), past);
        let other_pending = Record::new(other_id, "s2".into(), future);
        let one_time = Record::new_one_time("Extra".into(), 1.0, DoseType::Unit, future, None);

        let kept_ids = [
            today_pending.id.clone(),
            future_rescheduled.id.clone(),
            future_taken.id.clone(),
            past_pending.id.clone(),
            other_pending.id.clone(),
            one_time.id.clone(),
        ];
        let removed_id = future_pending.id.clone();
        tracker.records.extend([
            today_pending,
            future_pending,
            future_rescheduled,
            future_taken,
            past_pending,
            other_pending,
            one_time,
        ]);

        let removed = tracker.remove_future_empty_records(&medication_id);

        assert_eq!(removed, 1);
        assert!(!tracker.records.iter().any(|r| r.id == removed_id));
        for id in kept_ids {
            assert!(tracker.records.iter().any(|r| r.id == id));
        }
    }

    /// Tracker with one medication and one pending record due now.
    fn tracker_with_dose(
        dose_type: DoseType,
        stock: f32,
        pill_dose: f32,
        dose: f32,
    ) -> (MedicationTracker, String) {
        let mut medication = Medication::new("Test".into(), stock);
        medication.dose_type = dose_type;
        medication.pill_dose = pill_dose;
        let mut schedule = crate::application::medication::schedule::Schedule::new(
            [12, 0],
            Some(crate::application::medication::periodtype::PeriodType::Daily),
            1,
            dose,
        );
        schedule.id = "schedule-id".into();
        medication.schedules.push(schedule);
        let medication_id = medication.id.clone();
        let record = Record::new(medication_id, "schedule-id".into(), Utc::now());
        let record_id = record.id.clone();
        let mut tracker = MedicationTracker::new();
        tracker.medications.push(medication);
        tracker.records.push(record);
        (tracker, record_id)
    }

    fn stock_after_taking(dose_type: DoseType, stock: f32, pill_dose: f32, dose: f32) -> f32 {
        let (mut tracker, record_id) = tracker_with_dose(dose_type, stock, pill_dose, dose);
        tracker.mark_as_taken(&record_id);
        tracker.medications[0].stock
    }

    #[test]
    fn mass_units_deduct_dose_divided_by_amount_per_piece() {
        assert_eq!(stock_after_taking(DoseType::Mg, 10.0, 500.0, 1000.0), 8.0);
        assert_eq!(stock_after_taking(DoseType::Mcg, 10.0, 50.0, 25.0), 9.5);
    }

    #[test]
    fn volume_units_work_with_stock_in_ml_or_in_bottles() {
        // Stock counted in ml: one "piece" is 1 ml.
        assert_eq!(stock_after_taking(DoseType::Ml, 100.0, 1.0, 5.0), 95.0);
        // Stock counted in 100 ml bottles.
        assert_eq!(stock_after_taking(DoseType::Ml, 2.0, 100.0, 5.0), 1.95);
        // Measuring spoon doses against a bottle holding 20 spoons.
        assert_eq!(stock_after_taking(DoseType::Tsp, 2.0, 20.0, 2.0), 1.9);
    }

    #[test]
    fn container_count_units_use_amount_per_container() {
        // A 200-puff inhaler counted as one piece of stock.
        assert_eq!(stock_after_taking(DoseType::Puff, 2.0, 200.0, 2.0), 1.99);
        // Drops counted directly (pill_dose 1).
        assert_eq!(stock_after_taking(DoseType::Drop, 50.0, 1.0, 3.0), 47.0);
    }

    #[test]
    fn item_units_ignore_a_leftover_pill_dose() {
        // pill_dose 500 is left over from when the unit was mg; one tablet
        // taken must still remove one tablet, not 1/500 of one.
        for unit in [
            DoseType::Piece,
            DoseType::Sachet,
            DoseType::Patch,
            DoseType::Suppository,
        ] {
            assert_eq!(stock_after_taking(unit, 10.0, 500.0, 2.0), 8.0, "{unit:?}");
        }
    }

    #[test]
    fn untaking_restores_exactly_what_was_deducted_for_every_unit() {
        for unit in DoseType::ALL {
            let (mut tracker, record_id) = tracker_with_dose(unit, 10.0, 2.0, 1.0);
            tracker.mark_as_taken(&record_id);
            assert!(tracker.medications[0].stock < 10.0, "{unit:?}");
            tracker.mark_as_taken(&record_id);
            assert_eq!(tracker.medications[0].stock, 10.0, "{unit:?}");
        }
    }

    #[test]
    fn days_left_for_item_units_ignores_leftover_pill_dose() {
        let (mut tracker, _) = tracker_with_dose(DoseType::Piece, 10.0, 500.0, 1.0);
        let medication_id = tracker.medications[0].id.clone();
        tracker.records.clear();
        tracker.records.push(Record::new(
            medication_id.clone(),
            "schedule-id".into(),
            Utc::now() + Duration::hours(1),
        ));
        // 1 piece in the 28-day window -> 10 / (1/28) = 280 days.
        assert_eq!(tracker.days_left(&medication_id), Some(280));
    }

    fn stock_tracker(
        stock: f32,
        dose_type: DoseType,
        pill_dose: f32,
    ) -> (MedicationTracker, String) {
        let mut tracker = MedicationTracker::new();
        let mut medication = Medication::new("Stocked".into(), stock);
        medication.dose_type = dose_type;
        medication.pill_dose = pill_dose;
        let id = medication.id.clone();
        tracker.medications.push(medication);
        (tracker, id)
    }

    fn one_off(
        tracker: &mut MedicationTracker,
        source: Option<&str>,
        dose: f32,
        dose_type: DoseType,
    ) -> String {
        tracker.insert_one_time_record(
            "Dose".into(),
            dose,
            dose_type,
            Utc::now(),
            source.map(str::to_owned),
        )
    }

    fn pills_deducted(tracker: &MedicationTracker, id: &str) -> f32 {
        tracker
            .records
            .iter()
            .find(|r| r.id == id)
            .unwrap()
            .pills_deducted
    }

    #[test]
    fn one_time_dose_from_medication_deducts_and_restores_one_piece() {
        let (mut tracker, med) = stock_tracker(20.0, DoseType::Unit, 1.0);
        let id = one_off(&mut tracker, Some(&med), 1.0, DoseType::Unit);
        assert!(
            tracker
                .records
                .iter()
                .find(|r| r.id == id)
                .unwrap()
                .medication_id
                .is_empty()
        );

        tracker.mark_as_taken(&id);
        assert_eq!(tracker.medications[0].stock, 19.0);
        assert_eq!(pills_deducted(&tracker, &id), 1.0);

        tracker.mark_as_taken(&id); // un-take
        assert_eq!(tracker.medications[0].stock, 20.0);
        assert_eq!(pills_deducted(&tracker, &id), 0.0);
    }

    #[test]
    fn one_time_dose_uses_pill_dose_to_convert_units() {
        let (mut tracker, med) = stock_tracker(10.0, DoseType::Mg, 500.0);
        let id = one_off(&mut tracker, Some(&med), 1000.0, DoseType::Mg);
        tracker.mark_as_taken(&id);
        assert_eq!(tracker.medications[0].stock, 8.0);
        assert_eq!(pills_deducted(&tracker, &id), 2.0);
    }

    #[test]
    fn one_time_dose_is_capped_at_available_stock_and_restores_only_that() {
        let (mut tracker, med) = stock_tracker(1.5, DoseType::Unit, 1.0);
        let id = one_off(&mut tracker, Some(&med), 4.0, DoseType::Unit);
        tracker.mark_as_taken(&id);
        assert_eq!(tracker.medications[0].stock, 0.0);
        assert_eq!(pills_deducted(&tracker, &id), 1.5);
        tracker.mark_as_taken(&id);
        assert_eq!(tracker.medications[0].stock, 1.5);
    }

    #[test]
    fn free_text_one_time_dose_never_touches_stock() {
        let (mut tracker, _) = stock_tracker(20.0, DoseType::Unit, 1.0);
        let id = one_off(&mut tracker, None, 1.0, DoseType::Unit);
        tracker.mark_as_taken(&id);
        assert_eq!(tracker.medications[0].stock, 20.0);
        assert_eq!(pills_deducted(&tracker, &id), 0.0);
    }

    #[test]
    fn invalid_pill_dose_or_dose_deducts_nothing() {
        let (mut tracker, med) = stock_tracker(20.0, DoseType::Mg, 500.0);
        tracker.medications[0].pill_dose = 0.0;
        let id = one_off(&mut tracker, Some(&med), 500.0, DoseType::Mg);
        tracker.mark_as_taken(&id);
        assert_eq!(tracker.medications[0].stock, 20.0);

        tracker.medications[0].pill_dose = 500.0;
        let zero = one_off(&mut tracker, Some(&med), 0.0, DoseType::Mg);
        tracker.mark_as_taken(&zero);
        assert_eq!(tracker.medications[0].stock, 20.0);
    }

    #[test]
    fn repeated_take_paths_cannot_double_deduct() {
        let (mut tracker, med) = stock_tracker(20.0, DoseType::Unit, 1.0);
        let id = one_off(&mut tracker, Some(&med), 1.0, DoseType::Unit);
        tracker.mark_as_taken_at(&id, Utc::now());
        // Direct second deduction (as if taken twice) is a no-op.
        tracker.deduct_stock(&id);
        assert_eq!(tracker.medications[0].stock, 19.0);
    }

    #[test]
    fn miss_skip_reschedule_and_delete_keep_stock_consistent() {
        let (mut tracker, med) = stock_tracker(20.0, DoseType::Unit, 1.0);
        let id = one_off(&mut tracker, Some(&med), 1.0, DoseType::Unit);

        tracker.mark_as_missed(&id); // never applies to one-time records
        assert_eq!(tracker.medications[0].stock, 20.0);

        tracker.mark_as_taken(&id);
        assert_eq!(tracker.medications[0].stock, 19.0);
        tracker.reschedule_record(&id, Utc::now());
        assert_eq!(tracker.medications[0].stock, 20.0);

        tracker.mark_as_taken(&id);
        tracker.mark_as_skipped(&id);
        assert_eq!(tracker.medications[0].stock, 20.0);

        tracker.mark_as_skipped(&id); // back to pending
        tracker.mark_as_taken(&id);
        assert_eq!(tracker.medications[0].stock, 19.0);
        assert!(tracker.delete_one_time_record(&id));
        assert_eq!(tracker.medications[0].stock, 20.0);
    }

    #[test]
    fn old_one_time_json_without_source_loads_as_free_text() {
        let json = r#"{"name":"Old","dose":2.0,"dose_type":"Mg"}"#;
        let data: crate::application::medication::record::OneTimeData =
            serde_json::from_str(json).unwrap();
        assert_eq!(data.source_medication_id, None);
    }
}
