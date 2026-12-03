//! Daily prayer (sholat) times from a position and a date, computed locally.
//!
//! The sun's position follows the praytimes.org approximation (accurate to
//! about a minute). Angles are Kemenag RI's: Fajr at the sun 20° below the
//! horizon, Isha at 18°, Asr when a shadow equals its object plus noon shadow
//! (Shafi'i), plus 2 minutes of ihtiyat on every time but sunrise. Pure.
//
// ponytail: one fixed method (Kemenag). Add a `[prayer] method` config with
// other angle sets (MWL 18/17, ISNA 15/15, Umm al-Qura) when someone outside
// Indonesia asks.

/// The five prayers, in daily order.
pub const NAMES: [&str; 5] = ["Subuh", "Dzuhur", "Ashar", "Maghrib", "Isya"];

const FAJR_ANGLE: f64 = 20.0;
const ISHA_ANGLE: f64 = 18.0;
/// Refraction plus the sun's radius at sunrise/sunset.
const HORIZON: f64 = 0.833;
const IHTIYAT_MIN: f64 = 2.0;

fn sin(d: f64) -> f64 {
    d.to_radians().sin()
}
fn cos(d: f64) -> f64 {
    d.to_radians().cos()
}
fn tan(d: f64) -> f64 {
    d.to_radians().tan()
}

/// Declination (degrees) and equation of time (hours) at Julian day `jd`.
fn sun(jd: f64) -> (f64, f64) {
    let d = jd - 2_451_545.0;
    let g = (357.529 + 0.985_600_28 * d).rem_euclid(360.0);
    let q = (280.459 + 0.985_647_36 * d).rem_euclid(360.0);
    let l = (q + 1.915 * sin(g) + 0.020 * sin(2.0 * g)).rem_euclid(360.0);
    let e = 23.439 - 0.000_000_36 * d;
    let ra = (cos(e) * sin(l)).atan2(cos(l)).to_degrees() / 15.0;
    let eqt = q / 15.0 - ra.rem_euclid(24.0);
    let eqt = (eqt + 12.0).rem_euclid(24.0) - 12.0;
    let decl = (sin(e) * sin(l)).asin().to_degrees();
    (decl, eqt)
}

/// Prayer times for one local day, in minutes after local midnight:
/// Subuh, Dzuhur, Ashar, Maghrib, Isya (see [`NAMES`]). A time the sun never
/// reaches (polar days) is `None`.
///
/// `days` is the local date as days since 1970-01-01, `offset` the local UTC
/// offset in seconds.
pub fn times(lat: f64, lon: f64, days: i64, offset: i32) -> [Option<u32>; 5] {
    // Julian day at 00:00 UTC of the date, shifted to local solar midnight.
    let jd = days as f64 + 2_440_587.5 - lon / (15.0 * 24.0);
    let tz = f64::from(offset) / 3_600.0;
    let noon = |hour: f64| 12.0 - sun(jd + hour / 24.0).1;
    // Hours from noon until the sun is at `alt` degrees (negative: below).
    let span = |alt: f64, hour: f64| -> Option<f64> {
        let decl = sun(jd + hour / 24.0).0;
        let c = (sin(alt) - sin(decl) * sin(lat)) / (cos(decl) * cos(lat));
        (-1.0..=1.0)
            .contains(&c)
            .then(|| c.acos().to_degrees() / 15.0)
    };
    let asr_alt = |hour: f64| {
        let decl = sun(jd + hour / 24.0).0;
        (1.0 / (1.0 + tan((lat - decl).abs()))).atan().to_degrees()
    };
    // One refinement from praytimes' default guesses is enough for minutes.
    let fajr = span(-FAJR_ANGLE, 5.0).map(|t| noon(5.0) - t);
    let dhuhr = Some(noon(12.0));
    let asr = span(asr_alt(13.0), 13.0).map(|t| noon(13.0) + t);
    let maghrib = span(-HORIZON, 18.0).map(|t| noon(18.0) + t);
    let isha = span(-ISHA_ANGLE, 18.0).map(|t| noon(18.0) + t);
    [fajr, dhuhr, asr, maghrib, isha].map(|t| {
        t.map(|h| {
            let local = (h + tz - lon / 15.0) * 60.0 + IHTIYAT_MIN;
            (local.round() as i64).rem_euclid(1_440) as u32
        })
    })
}

/// The next prayer strictly after `now_unix`: (index into [`NAMES`], unix
/// time). Looks at today and tomorrow, so it always finds one outside the
/// polar circles.
pub fn next_after(lat: f64, lon: f64, now_unix: i64, offset: i32) -> Option<(usize, i64)> {
    let today = (now_unix + i64::from(offset)).div_euclid(86_400);
    (today..=today + 1).find_map(|days| {
        let midnight = days * 86_400 - i64::from(offset);
        times(lat, lon, days, offset)
            .iter()
            .enumerate()
            .filter_map(|(i, m)| m.map(|m| (i, midnight + i64::from(m) * 60)))
            .find(|(_, at)| *at > now_unix)
    })
}

/// "HH:MM" for minutes after midnight.
pub fn hhmm(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}
