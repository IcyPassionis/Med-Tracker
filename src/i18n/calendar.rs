use super::lookup::t;
use chrono::Weekday;

fn weekday_id(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "mon",
        Weekday::Tue => "tue",
        Weekday::Wed => "wed",
        Weekday::Thu => "thu",
        Weekday::Fri => "fri",
        Weekday::Sat => "sat",
        Weekday::Sun => "sun",
    }
}

/// "Mon"
pub fn weekday_short(day: Weekday) -> String {
    t(&format!("weekday.{}.short", weekday_id(day)))
}

/// "Mo"
pub fn weekday_min(day: Weekday) -> String {
    t(&format!("weekday.{}.min", weekday_id(day)))
}

/// "January" for month 1..=12. Other numbers return the key, never panic.
fn month_name(month: u32) -> String {
    t(&format!("month.{month}"))
}

/// "January 2026" in the active language's word order.
pub fn month_year(date: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    super::lookup::tr(
        "format.month_year",
        &[&month_name(date.month()), &date.year()],
    )
}
