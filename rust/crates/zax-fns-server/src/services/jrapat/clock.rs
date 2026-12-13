//! The virtual clock the emulated centres live by: it starts at the configured date and time
//! (a race day of the database, years ago) and runs from there, at real speed or faster.

use std::time::Instant;

use super::data::Date;

/// A virtual moment: a date and the minutes after its midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment {
    pub date: Date,
    pub minute: u16,
}

impl Moment {
    /// `yyyy-mm-dd hh:mm` (`hh:mm` optional, midnight then).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let (date, time) = text.split_once([' ', 'T']).unwrap_or((text, "00:00"));
        let date = Date::parse(date)?;
        let (hours, minutes) = time.trim().split_once(':')?;
        let (hours, minutes): (u16, u16) = (hours.parse().ok()?, minutes.parse().ok()?);
        (hours < 24 && minutes < 60).then_some(Self {
            date,
            minute: hours * 60 + minutes,
        })
    }

    /// Minutes since 1970-01-01 00:00.
    #[must_use]
    pub fn minutes(self) -> i64 {
        self.date.days() * 1440 + i64::from(self.minute)
    }

    /// The moment `minutes` after 1970-01-01 00:00.
    #[must_use]
    pub fn from_minutes(minutes: i64) -> Self {
        Self {
            date: Date::from_days(minutes.div_euclid(1440)),
            minute: u16::try_from(minutes.rem_euclid(1440)).unwrap_or(0),
        }
    }

    /// `hhmm`, as the replies give times.
    #[must_use]
    pub fn hhmm(self) -> String {
        format!("{:02}{:02}", self.minute / 60, self.minute % 60)
    }

    /// `yymmddhhmm`, the guidelines' stamp.
    #[must_use]
    pub fn stamp(self) -> String {
        format!(
            "{:02}{:02}{:02}{}",
            self.date.year % 100,
            self.date.month,
            self.date.day,
            self.hhmm()
        )
    }
}

impl std::fmt::Display for Moment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {:02}:{:02}",
            self.date,
            self.minute / 60,
            self.minute % 60
        )
    }
}

/// A clock started at a virtual moment.
#[derive(Debug, Clone)]
pub struct Clock {
    from: Moment,
    anchor: Instant,
    /// Virtual seconds per real second.
    speed: f64,
}

impl Clock {
    /// A clock at `from` now, running `speed` times faster than real time.
    #[must_use]
    pub fn new(from: Moment, speed: f64) -> Self {
        Self {
            from,
            anchor: Instant::now(),
            speed: if speed.is_finite() && speed > 0.0 {
                speed
            } else {
                1.0
            },
        }
    }

    /// The virtual moment now.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn now(&self) -> Moment {
        let elapsed = self.anchor.elapsed().as_secs_f64() * self.speed / 60.0;
        Moment::from_minutes(self.from.minutes() + elapsed as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_parse_and_print() {
        let moment = Moment::parse("1992-12-27 15:25").unwrap();
        assert_eq!(moment.to_string(), "1992-12-27 15:25");
        assert_eq!(moment.stamp(), "9212271525");
        assert_eq!(Moment::from_minutes(moment.minutes()), moment);
        assert_eq!(Moment::parse("1992-12-27").unwrap().minute, 0);
        assert!(Moment::parse("1992-12-27 25:00").is_none());
    }

    #[test]
    fn a_new_clock_starts_where_asked() {
        let start = Moment::parse("2000-05-28 09:30").unwrap();
        assert_eq!(Clock::new(start, 60.0).now().date, start.date);
    }
}
