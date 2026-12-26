//! Quiet hours: `22:00-07:30`, in local time, also over midnight.

use anyhow::{Context as _, Result, ensure};

/// Whether a time of the day in minutes is inside. An empty text is never quiet.
fn covers(hours: &str, minute: u32) -> Result<bool> {
    if hours.is_empty() {
        return Ok(false);
    }
    let (from, to) = hours.split_once('-').context("quiet hours look like 22:00-07:30")?;
    let (from, to) = (parse(from)?, parse(to)?);
    ensure!(from != to, "quiet hours need a beginning and an end");
    Ok(if from < to { (from..to).contains(&minute) } else { minute >= from || minute < to })
}

fn parse(time: &str) -> Result<u32> {
    let (h, m) = time.trim().split_once(':').context("a time looks like 22:00")?;
    let (h, m): (u32, u32) = (h.parse()?, m.parse()?);
    ensure!(h < 24 && m < 60, "{time} is no time of the day");
    Ok(h * 60 + m)
}

/// Whether it is quiet now.
pub fn is_now(hours: &str) -> Result<bool> {
    let now = jiff::Zoned::now();
    covers(hours, now.hour().unsigned_abs() as u32 * 60 + now.minute().unsigned_abs() as u32)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn over_midnight_and_by_day() {
        for (minute, quiet) in
            [(21 * 60 + 59, false), (22 * 60, true), (0, true), (7 * 60 + 29, true), (7 * 60 + 30, false)]
        {
            assert_eq!(covers("22:00-07:30", minute).unwrap(), quiet, "{minute}");
        }
        assert!(covers("12:00-13:00", 750).unwrap() && !covers("12:00-13:00", 780).unwrap());
        assert!(!covers("", 0).unwrap());
        for bad in ["22", "22:00", "25:00-07:00", "a:b-c:d", "07:00-07:00"] {
            assert!(covers(bad, 0).is_err(), "{bad}");
        }
    }
}
