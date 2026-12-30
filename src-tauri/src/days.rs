//! Days and moments, in the time of this computer unless it says otherwise.
use jiff::{
    civil::{Date, DateTime},
    tz::TimeZone,
    Timestamp, ZonedDateTime,
};

pub fn today() -> Date {
    ZonedDateTime::now().date()
}
/// Today in UTC, the time that the servers of Wikimedia use.
pub fn utc() -> Date {
    Timestamp::now().to_zoned_datetime(TimeZone::UTC).date()
}
pub fn year() -> i32 {
    today().year().into()
}
/// Seconds since 1970.
pub fn seconds() -> i64 {
    Timestamp::now().as_second()
}
/// None if there is no such day.
pub fn of(year: i32, month: u32, day: u32) -> Option<Date> {
    Date::new(
        year.try_into().ok()?,
        month.try_into().ok()?,
        day.try_into().ok()?,
    )
    .ok()
}
/// "2026-12-30" and nothing else. Not with `parse`: that also takes a date with a time behind it.
pub fn read(s: &str) -> Option<Date> {
    Date::strptime("%Y-%m-%d", s).ok()
}
/// The day of a time as the Internet Archive writes it, such as 20090601120000.
pub fn stamp(s: &str) -> Option<Date> {
    Date::strptime("%Y%m%d", s.get(..8)?).ok()
}
/// How many days `to` is after `from`.
pub fn between(from: Date, to: Date) -> i64 {
    to.duration_since(from).as_hours() / 24
}
/// Seconds since 1970 of a time on the clock of this computer.
pub fn moment(at: DateTime) -> Option<i64> {
    moment_in(&TimeZone::system(), at)
}
/// When the clock goes back, the first of the two. When it goes forward, a time that is left out becomes an hour later.
fn moment_in(zone: &TimeZone, at: DateTime) -> Option<i64> {
    let t = zone.to_ambiguous_timestamp(at).compatible().ok()?;
    Some(t.as_second())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_a_whole_date() {
        assert_eq!(read("2026-12-30"), of(2026, 12, 30));
        // The name of a backup from before putting one back: that one is never cleared away.
        for s in [
            "2026-12-30-1205",
            "2026-12-30T12:05",
            "20261230",
            "2026-02-30",
            "",
        ] {
            assert_eq!(read(s), None, "{s}");
        }
        assert_eq!(stamp("20090601120000"), of(2009, 6, 1));
        assert_eq!((stamp("2009"), stamp("20091301")), (None, None));
        assert_eq!((of(2025, 2, 29), of(2026, 0, 1)), (None, None));
    }
    #[test]
    fn counts_days() {
        let (a, b) = (of(2026, 12, 30).unwrap(), of(2027, 1, 2).unwrap());
        assert_eq!((between(a, b), between(b, a), between(a, a)), (3, -3, 0));
    }
    #[test]
    fn when_the_clock_changes() {
        let zone = TimeZone::get("Europe/Brussels").unwrap();
        let at = |s: &str| moment_in(&zone, s.parse().unwrap());
        let utc = |s: &str| Some(s.parse::<Timestamp>().unwrap().as_second());
        assert_eq!(at("2026-12-30T03:00"), utc("2026-12-30T02:00Z"));
        // 02:30 does not exist on this day, and exists twice on the other.
        assert_eq!(at("2027-03-28T02:30"), utc("2027-03-28T01:30Z"));
        assert_eq!(at("2026-10-25T02:30"), utc("2026-10-25T00:30Z"));
    }
}
