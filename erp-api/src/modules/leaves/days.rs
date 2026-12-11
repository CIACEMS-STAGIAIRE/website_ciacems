//! Day arithmetic for leave, in tenths of a day: half a day = 5, a day = 10.
//! Only Monday to Friday count, public holidays excluded (decided by the CTO).

use time::{Date, Weekday};

/// Tenths of a day earned per full month of service (2.2 days, Ivorian Labour Code).
pub const ACCRUAL_PER_MONTH: i32 = 22;

/// Working days between `start` and `end` (inclusive), in tenths. `start_pm`: the leave starts
/// in the afternoon; `end_am`: it ends at noon. A single day with both flags counts 0.
pub fn count_tenths(start: Date, start_pm: bool, end: Date, end_am: bool, holidays: &[Date]) -> i32 {
    let works = |d: Date| !matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday) && !holidays.contains(&d);
    let mut total = 0;
    let mut d = start;
    while d <= end {
        if works(d) {
            total += 10;
        }
        match d.next_day() {
            Some(n) => d = n,
            None => break,
        }
    }
    if total == 0 {
        return 0;
    }
    if start_pm && works(start) {
        total -= 5;
    }
    if end_am && works(end) {
        total -= 5;
    }
    total.max(0)
}

/// Tenths earned from the later of the start date and the go-live date until `today`.
pub fn accrued_tenths(start: Option<Date>, go_live: Option<Date>, today: Date) -> i32 {
    let (Some(start), Some(go_live)) = (start, go_live) else { return 0 };
    let from = start.max(go_live);
    if from > today {
        return 0;
    }
    let mut months = (today.year() - from.year()) * 12 + (i32::from(today.month() as u8) - i32::from(from.month() as u8));
    let last_of_month = today.day() == today.month().length(today.year());
    if today.day() < from.day() && !last_of_month {
        months -= 1;
    }
    months.max(0) * ACCRUAL_PER_MONTH
}

/// "2,5 jours", "1 jour", "0,5 jour".
pub fn format_days(tenths: i32) -> String {
    let sign = if tenths < 0 { "-" } else { "" };
    let a = tenths.unsigned_abs();
    let number = if a.is_multiple_of(10) { format!("{}", a / 10) } else { format!("{},{}", a / 10, a % 10) };
    format!("{sign}{number} {}", if a >= 20 { "jours" } else { "jour" })
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;

    #[test]
    fn days_single_day() {
        assert_eq!(count_tenths(date!(2026 - 12 - 16), false, date!(2026 - 12 - 16), false, &[]), 10);
    }

    #[test]
    fn days_skip_weekend_and_holiday() {
        // Thu 6 → Tue 11 August 2026, Friday 7 is a public holiday: Thu, Mon, Tue.
        assert_eq!(count_tenths(date!(2026 - 08 - 06), false, date!(2026 - 08 - 11), false, &[date!(2026 - 08 - 07)]), 30);
    }

    #[test]
    fn days_half_days() {
        // Monday afternoon → Tuesday noon.
        assert_eq!(count_tenths(date!(2026 - 12 - 14), true, date!(2026 - 12 - 15), true, &[]), 10);
        // Same day, afternoon only.
        assert_eq!(count_tenths(date!(2026 - 12 - 14), true, date!(2026 - 12 - 14), false, &[]), 5);
    }

    #[test]
    fn days_half_flag_on_weekend_ignored() {
        // Starts on a Saturday afternoon: the Saturday did not count, so nothing to remove.
        assert_eq!(count_tenths(date!(2026 - 12 - 12), true, date!(2026 - 12 - 14), false, &[]), 10);
    }

    #[test]
    fn days_all_weekend() {
        assert_eq!(count_tenths(date!(2026 - 12 - 12), false, date!(2026 - 12 - 13), false, &[]), 0);
    }

    #[test]
    fn days_end_before_start() {
        assert_eq!(count_tenths(date!(2026 - 12 - 16), false, date!(2026 - 12 - 15), false, &[]), 0);
    }

    #[test]
    fn accrual_three_months() {
        assert_eq!(accrued_tenths(Some(date!(2027 - 01 - 15)), Some(date!(2027 - 01 - 01)), date!(2027 - 04 - 16)), 66);
        // The go-live date wins over an older start date.
        assert_eq!(accrued_tenths(Some(date!(2015 - 03 - 01)), Some(date!(2027 - 01 - 01)), date!(2027 - 03 - 01)), 44);
    }

    #[test]
    fn accrual_month_end() {
        assert_eq!(accrued_tenths(Some(date!(2027 - 01 - 31)), Some(date!(2027 - 01 - 01)), date!(2027 - 02 - 28)), 22);
        assert_eq!(accrued_tenths(Some(date!(2027 - 01 - 31)), Some(date!(2027 - 01 - 01)), date!(2027 - 02 - 27)), 0);
    }

    #[test]
    fn accrual_missing_start() {
        assert_eq!(accrued_tenths(None, Some(date!(2027 - 01 - 01)), date!(2027 - 06 - 01)), 0);
        assert_eq!(accrued_tenths(Some(date!(2027 - 01 - 01)), None, date!(2027 - 06 - 01)), 0);
        assert_eq!(accrued_tenths(Some(date!(2027 - 01 - 01)), Some(date!(2027 - 01 - 01)), date!(2026 - 12 - 01)), 0);
    }

    #[test]
    fn format_days_fr() {
        assert_eq!(format_days(25), "2,5 jours");
        assert_eq!(format_days(10), "1 jour");
        assert_eq!(format_days(5), "0,5 jour");
        assert_eq!(format_days(15), "1,5 jour");
        assert_eq!(format_days(20), "2 jours");
        assert_eq!(format_days(0), "0 jour");
        assert_eq!(format_days(-30), "-3 jours");
    }
}
