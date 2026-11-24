//! Minimal proleptic Gregorian calendar arithmetic for policy-supplied retention windows.
//!
//! The corpus expresses retention in **calendar months**, not fixed 365-day periods. This module
//! converts a UTC timestamp to civil date, adds whole months, clamps the day to the target month's
//! last day, and preserves the time of day.

const SECONDS_PER_DAY: u64 = 86_400;

/// Converts days since 1970-01-01 to `(year, month, day)` (proleptic Gregorian).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + i64::from(m <= 2), m as u32, d as u32)
}

/// Converts `(year, month, day)` to days since 1970-01-01.
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = month as i64 + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn last_day_of_month(year: i64, month: u32) -> u32 {
    let next_month = if month == 12 { 1 } else { month + 1 };
    let next_year = if month == 12 { year + 1 } else { year };
    (days_from_civil(next_year, next_month, 1) - days_from_civil(year, month, 1)) as u32
}

/// Adds `months` calendar months to `utc_s`, preserving time-of-day and clamping the day.
///
/// Examples: 2024-01-31 + 1 month -> 2024-02-29; 2023-01-31 + 1 month -> 2023-02-28.
#[must_use]
pub fn add_calendar_months_utc(utc_s: u64, months: u32) -> u64 {
    let days = i64::try_from(utc_s / SECONDS_PER_DAY).unwrap_or(i64::MAX);
    let time_of_day = utc_s % SECONDS_PER_DAY;
    let (year, month, day) = civil_from_days(days);
    let total_months = year
        .saturating_mul(12)
        .saturating_add(i64::from(month) - 1)
        .saturating_add(i64::from(months));
    let target_year = total_months.div_euclid(12);
    let target_month = (total_months.rem_euclid(12) + 1) as u32;
    let target_day = day.min(last_day_of_month(target_year, target_month));
    let target_days = days_from_civil(target_year, target_month, target_day);
    u64::try_from(target_days)
        .unwrap_or(0)
        .saturating_mul(SECONDS_PER_DAY)
        .saturating_add(time_of_day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(year: i64, month: u32, day: u32, hour: u64) -> u64 {
        u64::try_from(days_from_civil(year, month, day))
            .expect("days")
            .saturating_mul(SECONDS_PER_DAY)
            .saturating_add(hour * 3_600)
    }

    #[test]
    fn calendar_months_clamp_to_the_last_day_and_preserve_time() {
        let jan_31 = utc(2024, 1, 31, 12);
        let feb_29 = utc(2024, 2, 29, 12);
        assert_eq!(add_calendar_months_utc(jan_31, 1), feb_29);

        let jan_31_2023 = utc(2023, 1, 31, 12);
        let feb_28_2023 = utc(2023, 2, 28, 12);
        assert_eq!(add_calendar_months_utc(jan_31_2023, 1), feb_28_2023);

        let feb_29_2024 = utc(2024, 2, 29, 9);
        let feb_28_2025 = utc(2025, 2, 28, 9);
        assert_eq!(add_calendar_months_utc(feb_29_2024, 12), feb_28_2025);

        let mar_31 = utc(2024, 3, 31, 23);
        let apr_30 = utc(2024, 4, 30, 23);
        assert_eq!(add_calendar_months_utc(mar_31, 1), apr_30);
    }

    #[test]
    fn zero_months_is_identity() {
        let value = utc(2026, 11, 5, 10);
        assert_eq!(add_calendar_months_utc(value, 0), value);
    }
}
