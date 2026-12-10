use iced::{Subscription, time};

use crate::application::{
    app::App, medication::occurrencestatus::OccurrenceStatus, message::Message,
    states::medicationtracker::MedicationTracker,
};
use crate::update::generate_records::generate_future_records;
use chrono::{DateTime, Local, Utc};

pub fn update_time(_state: &App) -> Subscription<Message> {
    time::every(time::Duration::from_secs(30)).map(|_| Message::TimeCheck)
}

pub fn check_new_day(tracker: &mut MedicationTracker) {
    let today = Local::now().date_naive();
    let is_new_day = match tracker.last_generation_date {
        Some(last_date) => today > last_date,
        None => true,
    };
    if is_new_day {
        tracker.last_generation_date = Some(today);
        generate_future_records(tracker);
        println!("New day detected: {today}. Generated future records.");
    }
}

pub fn check_medication_schedule(
    tracker: &MedicationTracker,
    alarm_time_minutes: u32,
) -> Vec<String> {
    alarming_records_at(tracker, alarm_time_minutes, Utc::now())
}

/// Pending records alarm when due and still inside the alarm window, measured
/// in elapsed time so a dose keeps alarming across midnight. Records older
/// than yesterday (local date) never alarm; for `alarm_time_minutes == 0`
/// (infinite window) that is the only bound.
fn alarming_records_at(
    tracker: &MedicationTracker,
    alarm_time_minutes: u32,
    now: DateTime<Utc>,
) -> Vec<String> {
    let oldest_date = now.with_timezone(&Local).date_naive() - chrono::Days::new(1);
    tracker
        .records
        .iter()
        .filter(|record| matches!(record.occurrence_status, OccurrenceStatus::Pending))
        .filter(|record| record.time.with_timezone(&Local).date_naive() >= oldest_date)
        .filter(|record| {
            let elapsed = now.signed_duration_since(record.time).num_minutes();
            elapsed >= 0 && (alarm_time_minutes == 0 || elapsed <= alarm_time_minutes as i64)
        })
        .map(|record| record.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::medication::dosetype::DoseType;
    use chrono::Utc;

    #[test]
    fn one_time_record_created_at_local_now_is_found_by_alarm_scan() {
        let mut tracker = MedicationTracker::new();
        let record_id = tracker.insert_one_time_record(
            "Local alarm".into(),
            1.0,
            DoseType::Mg,
            Utc::now(),
            None,
        );

        assert!(check_medication_schedule(&tracker, 15).contains(&record_id));
    }

    #[test]
    fn alarm_scan_uses_configured_window_and_zero_is_infinite() {
        let mut tracker = MedicationTracker::new();
        let record_id = tracker.insert_one_time_record(
            "Long alarm".into(),
            1.0,
            DoseType::Mg,
            Utc::now() - chrono::Duration::minutes(20),
            None,
        );

        assert!(!check_medication_schedule(&tracker, 15).contains(&record_id));
        assert!(check_medication_schedule(&tracker, 30).contains(&record_id));
        assert!(check_medication_schedule(&tracker, 0).contains(&record_id));
    }

    fn local_utc(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
        use chrono::TimeZone;
        Local
            .with_ymd_and_hms(y, m, d, h, min, 0)
            .earliest()
            .unwrap()
            .with_timezone(&Utc)
    }

    fn tracker_with_dose(time: DateTime<Utc>) -> (MedicationTracker, String) {
        let mut tracker = MedicationTracker::new();
        let id = tracker.insert_one_time_record("Late dose".into(), 1.0, DoseType::Mg, time, None);
        (tracker, id)
    }

    #[test]
    fn dose_before_midnight_still_alarms_after_midnight() {
        let (tracker, id) = tracker_with_dose(local_utc(2026, 6, 10, 23, 55));
        let now = local_utc(2026, 6, 11, 0, 5);
        assert!(alarming_records_at(&tracker, 15, now).contains(&id));
    }

    #[test]
    fn dose_before_midnight_stops_alarming_when_window_ends() {
        let (tracker, id) = tracker_with_dose(local_utc(2026, 6, 10, 23, 55));
        let now = local_utc(2026, 6, 11, 0, 20);
        assert!(!alarming_records_at(&tracker, 15, now).contains(&id));
    }

    #[test]
    fn infinite_window_is_bounded_to_yesterday_and_today() {
        let now = local_utc(2026, 6, 11, 0, 5);
        let (tracker, yesterday) = tracker_with_dose(local_utc(2026, 6, 10, 8, 0));
        assert!(alarming_records_at(&tracker, 0, now).contains(&yesterday));
        let (tracker, old) = tracker_with_dose(local_utc(2026, 6, 9, 23, 59));
        assert!(!alarming_records_at(&tracker, 0, now).contains(&old));
    }

    #[test]
    fn future_record_does_not_alarm() {
        let now = local_utc(2026, 6, 11, 0, 5);
        let (tracker, id) = tracker_with_dose(local_utc(2026, 6, 11, 0, 10));
        assert!(!alarming_records_at(&tracker, 15, now).contains(&id));
    }
}
