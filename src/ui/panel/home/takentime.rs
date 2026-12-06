//! Validation of the "Pick Exact Time" form. Pure functions, no UI and no clock
//! access, so every rule can be unit-tested.

use chrono::{DateTime, Datelike, Duration, Local, LocalResult, NaiveDate, NaiveDateTime, Utc};

/// How long before its scheduled time a dose may be recorded as taken. Taking a dose
/// slightly early (the evening before a 00:30 dose) is realistic; days early is a typo.
pub const MAX_EARLY_HOURS: i64 = 24;

/// Raw text of the five fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TakenInput {
    pub day: String,
    pub month: String,
    pub year: String,
    pub hour: String,
    pub minute: String,
}

impl TakenInput {
    /// All fields prefilled from a local date and time (zero-padded like the placeholders).
    pub fn from_local(now: NaiveDateTime) -> Self {
        Self {
            day: format!("{:02}", now.day()),
            month: format!("{:02}", now.month()),
            year: format!("{:04}", now.year()),
            hour: format!("{:02}", chrono::Timelike::hour(&now)),
            minute: format!("{:02}", chrono::Timelike::minute(&now)),
        }
    }
}

/// Why a taken time was rejected. `message_key` is an i18n key; `Day` carries the
/// number of days the chosen month has, used as `{0}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakenTimeError {
    Year,
    Month,
    Day {
        days_in_month: u32,
    },
    Hour,
    Minute,
    /// The local time was skipped by a daylight-saving change.
    DstGap,
    Future,
    TooEarly,
}

impl TakenTimeError {
    pub fn message_key(self) -> &'static str {
        match self {
            Self::Year => "taken.error.year",
            Self::Month => "taken.error.month",
            Self::Day { .. } => "taken.error.day",
            Self::Hour => "taken.error.hour",
            Self::Minute => "taken.error.minute",
            Self::DstGap => "taken.error.dst_gap",
            Self::Future => "taken.error.future",
            Self::TooEarly => "taken.error.too_early",
        }
    }
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn parse_in_range(text: &str, min: u32, max: u32) -> Option<u32> {
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|value| (min..=max).contains(value))
}

/// Turns the form into a UTC instant.
///
/// Rules, checked in this order: year 1000–9999, month 1–12, day valid for that
/// month (Feb 29 only in leap years), hour 0–23, minute 0–59, the local time exists
/// (`LocalResult::None` is a daylight-saving gap, rejected), the instant is not after
/// `now`, and not more than [`MAX_EARLY_HOURS`] before `scheduled`.
/// During a daylight-saving overlap (`LocalResult::Ambiguous`) the earlier of the two
/// instants is used, the same choice the previous hour/minute-only panel made.
pub fn resolve_taken_time(
    input: &TakenInput,
    now: DateTime<Utc>,
    scheduled: DateTime<Utc>,
    to_utc: impl Fn(NaiveDateTime) -> LocalResult<DateTime<Utc>>,
) -> Result<DateTime<Utc>, TakenTimeError> {
    let year = parse_in_range(&input.year, 1000, 9999).ok_or(TakenTimeError::Year)? as i32;
    let month = parse_in_range(&input.month, 1, 12).ok_or(TakenTimeError::Month)?;
    let days = days_in_month(year, month);
    let day = parse_in_range(&input.day, 1, days).ok_or(TakenTimeError::Day {
        days_in_month: days,
    })?;
    let hour = parse_in_range(&input.hour, 0, 23).ok_or(TakenTimeError::Hour)?;
    let minute = parse_in_range(&input.minute, 0, 59).ok_or(TakenTimeError::Minute)?;

    let local = NaiveDate::from_ymd_opt(year, month, day)
        .and_then(|date| date.and_hms_opt(hour, minute, 0))
        .ok_or(TakenTimeError::Day {
            days_in_month: days,
        })?;
    let taken_at = match to_utc(local) {
        LocalResult::Single(instant) => instant,
        LocalResult::Ambiguous(earliest, _) => earliest,
        LocalResult::None => return Err(TakenTimeError::DstGap),
    };

    if taken_at > now {
        return Err(TakenTimeError::Future);
    }
    if taken_at < scheduled - Duration::hours(MAX_EARLY_HOURS) {
        return Err(TakenTimeError::TooEarly);
    }
    Ok(taken_at)
}

/// The system-timezone resolver used by the panel.
pub fn local_to_utc(local: NaiveDateTime) -> LocalResult<DateTime<Utc>> {
    use chrono::TimeZone;
    match Local.from_local_datetime(&local) {
        LocalResult::Single(dt) => LocalResult::Single(dt.with_timezone(&Utc)),
        LocalResult::Ambiguous(a, b) => {
            LocalResult::Ambiguous(a.with_timezone(&Utc), b.with_timezone(&Utc))
        }
        LocalResult::None => LocalResult::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn utc(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
    }

    /// Pretend local time is UTC.
    fn plain(local: NaiveDateTime) -> LocalResult<DateTime<Utc>> {
        LocalResult::Single(Utc.from_utc_datetime(&local))
    }

    fn input(day: &str, month: &str, year: &str, hour: &str, minute: &str) -> TakenInput {
        TakenInput {
            day: day.into(),
            month: month.into(),
            year: year.into(),
            hour: hour.into(),
            minute: minute.into(),
        }
    }

    fn now() -> DateTime<Utc> {
        utc(2026, 12, 6, 12, 0)
    }

    fn check(i: &TakenInput) -> Result<DateTime<Utc>, TakenTimeError> {
        resolve_taken_time(i, now(), utc(2026, 12, 6, 8, 0), plain)
    }

    #[test]
    fn prefill_is_zero_padded() {
        let local = NaiveDate::from_ymd_opt(2026, 3, 4)
            .unwrap()
            .and_hms_opt(5, 6, 0)
            .unwrap();
        assert_eq!(
            TakenInput::from_local(local),
            input("04", "03", "2026", "05", "06")
        );
    }

    #[test]
    fn accepts_a_valid_past_time() {
        assert_eq!(
            check(&input("6", "12", "2026", "9", "30")),
            Ok(utc(2026, 12, 6, 9, 30))
        );
    }

    #[test]
    fn accepts_exactly_now() {
        assert_eq!(
            check(&input("06", "12", "2026", "12", "00")),
            Ok(utc(2026, 12, 6, 12, 0))
        );
    }

    #[test]
    fn leap_day_only_in_leap_years() {
        let scheduled = utc(2024, 2, 29, 8, 0);
        let later = utc(2030, 1, 1, 0, 0);
        let ok = resolve_taken_time(
            &input("29", "02", "2024", "09", "00"),
            later,
            scheduled,
            plain,
        );
        assert_eq!(ok, Ok(utc(2024, 2, 29, 9, 0)));
        let bad = resolve_taken_time(
            &input("29", "02", "2025", "09", "00"),
            later,
            scheduled,
            plain,
        );
        assert_eq!(bad, Err(TakenTimeError::Day { days_in_month: 28 }));
        let century = resolve_taken_time(
            &input("29", "02", "2100", "09", "00"),
            later,
            scheduled,
            plain,
        );
        assert_eq!(century, Err(TakenTimeError::Day { days_in_month: 28 }));
        assert!(is_leap_year(2000));
    }

    #[test]
    fn thirty_and_thirty_one_day_months() {
        assert_eq!(
            check(&input("31", "04", "2026", "09", "00")),
            Err(TakenTimeError::Day { days_in_month: 30 })
        );
        assert_eq!(
            check(&input("31", "11", "2026", "09", "00")),
            Err(TakenTimeError::Day { days_in_month: 30 })
        );
        assert_eq!(days_in_month(2026, 12), 31);
        assert_eq!(days_in_month(2026, 13), 0);
    }

    #[test]
    fn rejects_out_of_range_and_empty_fields() {
        assert_eq!(
            check(&input("00", "12", "2026", "9", "0")),
            Err(TakenTimeError::Day { days_in_month: 31 })
        );
        assert_eq!(
            check(&input("", "12", "2026", "9", "0")),
            Err(TakenTimeError::Day { days_in_month: 31 })
        );
        assert_eq!(
            check(&input("6", "13", "2026", "9", "0")),
            Err(TakenTimeError::Month)
        );
        assert_eq!(
            check(&input("6", "0", "2026", "9", "0")),
            Err(TakenTimeError::Month)
        );
        assert_eq!(
            check(&input("6", "12", "26", "9", "0")),
            Err(TakenTimeError::Year)
        );
        assert_eq!(
            check(&input("6", "12", "", "9", "0")),
            Err(TakenTimeError::Year)
        );
        assert_eq!(
            check(&input("6", "12", "2026", "24", "0")),
            Err(TakenTimeError::Hour)
        );
        assert_eq!(
            check(&input("6", "12", "2026", "", "0")),
            Err(TakenTimeError::Hour)
        );
        assert_eq!(
            check(&input("6", "12", "2026", "9", "60")),
            Err(TakenTimeError::Minute)
        );
        assert_eq!(
            check(&input("6", "12", "2026", "9", "")),
            Err(TakenTimeError::Minute)
        );
    }

    #[test]
    fn rejects_the_future() {
        assert_eq!(
            check(&input("06", "12", "2026", "12", "01")),
            Err(TakenTimeError::Future)
        );
        assert_eq!(
            check(&input("07", "12", "2026", "00", "00")),
            Err(TakenTimeError::Future)
        );
    }

    #[test]
    fn allows_a_little_early_but_not_days_early() {
        // Scheduled 08:00 on the 6th: 24 h earlier is the earliest allowed instant.
        assert_eq!(
            check(&input("05", "12", "2026", "08", "00")),
            Ok(utc(2026, 12, 5, 8, 0))
        );
        assert_eq!(
            check(&input("05", "12", "2026", "07", "59")),
            Err(TakenTimeError::TooEarly)
        );
        assert_eq!(
            check(&input("01", "12", "2026", "08", "00")),
            Err(TakenTimeError::TooEarly)
        );
    }

    #[test]
    fn allows_a_later_day_than_the_record() {
        assert_eq!(
            resolve_taken_time(
                &input("06", "12", "2026", "10", "00"),
                now(),
                utc(2026, 12, 3, 8, 0),
                plain
            ),
            Ok(utc(2026, 12, 6, 10, 0))
        );
    }

    #[test]
    fn daylight_saving_gap_is_an_error_not_a_panic() {
        let gap = |_: NaiveDateTime| LocalResult::None;
        assert_eq!(
            resolve_taken_time(
                &input("06", "12", "2026", "02", "30"),
                now(),
                utc(2026, 12, 6, 8, 0),
                gap
            ),
            Err(TakenTimeError::DstGap)
        );
    }

    #[test]
    fn daylight_saving_overlap_uses_the_earlier_instant() {
        let overlap = |local: NaiveDateTime| {
            let first = Utc.from_utc_datetime(&local);
            LocalResult::Ambiguous(first, first + Duration::hours(1))
        };
        assert_eq!(
            resolve_taken_time(
                &input("06", "12", "2026", "09", "30"),
                now(),
                utc(2026, 12, 6, 8, 0),
                overlap
            ),
            Ok(utc(2026, 12, 6, 9, 30))
        );
    }

    #[test]
    fn every_error_has_an_english_message() {
        let english: std::collections::HashMap<String, String> =
            serde_json::from_str(include_str!("../../../../translations/English.json")).unwrap();
        for error in [
            TakenTimeError::Year,
            TakenTimeError::Month,
            TakenTimeError::Day { days_in_month: 30 },
            TakenTimeError::Hour,
            TakenTimeError::Minute,
            TakenTimeError::DstGap,
            TakenTimeError::Future,
            TakenTimeError::TooEarly,
        ] {
            assert!(english.contains_key(error.message_key()), "{error:?}");
        }
    }
}
