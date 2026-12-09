//! B850b: a moment as text in UTC for file names and reports (`2026-12-03_14-05-09`), with no date crate: the
//! per-launch logs (`logfile.rs`) and the per-match debug reports (`hst_play::debug_report`) are named by it, so
//! they sort by when they started.

/// `secs` since the Unix epoch as `YYYY-MM-DD_HH-MM-SS` (UTC).
pub fn utc(secs: u64) -> String {
    let (days, rest) = (secs / 86_400, secs % 86_400);
    let (y, m, d) = civil(days as i64);
    format!("{y:04}-{m:02}-{d:02}_{:02}-{:02}-{:02}", rest / 3600, rest / 60 % 60, rest % 60)
}

/// Now, as [`utc`]; the epoch where there is no clock to read (the browser).
pub fn now() -> String {
    utc(now_secs())
}

/// Seconds since the Unix epoch now.
pub fn now_secs() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Days since 1970-01-01 → (year, month, day) in the proleptic Gregorian calendar (Howard Hinnant's `civil_from_days`).
fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_stamps_read_as_the_calendar() {
        assert_eq!(utc(0), "1970-01-01_00-00-00");
        // 2000-02-29 (a leap day of a century year) 12:34:56
        assert_eq!(utc(951_827_696), "2000-02-29_12-34-56");
        assert_eq!(utc(1_796_299_509), "2026-12-03_12-05-09");
    }
}
