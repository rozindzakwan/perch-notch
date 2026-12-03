//! Prayer times against Kemenag RI references (Aladhan method 20, +2 min ihtiyat).

use perch_core::prayer::{hhmm, next_after, times};

/// 2026-11-17 as days since 1970-01-01.
const DAY: i64 = 20_774;

fn day(lat: f64, lon: f64, offset_h: i32) -> Vec<String> {
    times(lat, lon, DAY, offset_h * 3_600)
        .iter()
        .map(|m| hhmm(m.unwrap_or_else(|| panic!("a time"))))
        .collect()
}

#[test]
fn times_match_kemenag_within_a_minute() {
    // Denpasar (WITA) and Jakarta (WIB): Aladhan says 04:25 12:04 15:26 18:20 19:34
    // and 04:03 11:38 15:01 17:50 19:04 before ihtiyat.
    assert_eq!(
        day(-8.65, 115.216, 8),
        ["04:27", "12:06", "15:27", "18:22", "19:36"]
    );
    assert_eq!(
        day(-6.2, 106.816, 7),
        ["04:05", "11:40", "15:02", "17:52", "19:06"]
    );
}

#[test]
fn next_prayer_rolls_over_to_tomorrow_subuh() {
    let offset = 8 * 3_600;
    let midnight = DAY * 86_400 - i64::from(offset);
    // 15:00 local: Ashar (15:27) is next.
    let (i, at) = next_after(-8.65, 115.216, midnight + 15 * 3_600, offset).unwrap();
    assert_eq!((i, at), (2, midnight + (15 * 60 + 27) * 60));
    // 21:00 local: tomorrow's Subuh.
    let (i, at) = next_after(-8.65, 115.216, midnight + 21 * 3_600, offset).unwrap();
    assert_eq!(i, 0);
    assert!(at > midnight + 86_400 && at < midnight + 86_400 + 5 * 3_600);
}
