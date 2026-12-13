//! The race database JRA-PAT's centres answer from: a folder of CSV files, one row per meeting
//! day, race, runner and payout. The data is the player's own (historical results they
//! downloaded or wrote): nothing is shipped. Format in `docs/JRAPAT-DATA.md`.
//!
//! Dates are `yyyy-mm-dd`, times `hh:mm`, courses JRA's numbers 1-10 (1 Sapporo, 2 Hakodate,
//! 3 Fukushima, 4 Niigata, 5 Tokyo, 6 Nakayama, 7 Chukyo, 8 Kyoto, 9 Hanshin, 10 Kokura).

use std::collections::BTreeMap;
use std::path::Path;

/// A calendar date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Date {
    /// `yyyy-mm-dd` (or `yyyy/mm/dd`, `yyyymmdd`).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits: String = text.chars().filter(char::is_ascii_digit).collect();
        if digits.len() != 8 {
            return None;
        }
        let date = Self {
            year: digits[..4].parse().ok()?,
            month: digits[4..6].parse().ok()?,
            day: digits[6..].parse().ok()?,
        };
        ((1..=12).contains(&date.month) && (1..=31).contains(&date.day)).then_some(date)
    }

    /// Days since 1970-01-01.
    #[must_use]
    pub fn days(self) -> i64 {
        let (y, m, d) = (
            i64::from(self.year),
            i64::from(self.month),
            i64::from(self.day),
        );
        let y = if m <= 2 { y - 1 } else { y };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (m + 9) % 12;
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date `days` after 1970-01-01.
    #[must_use]
    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        Self {
            year: u16::try_from(year).unwrap_or(0),
            month: u8::try_from(month).unwrap_or(1),
            day: u8::try_from(day).unwrap_or(1),
        }
    }
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// One course's racing day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    pub date: Date,
    pub course: u8,
    /// The meeting of the year at this course (回).
    pub kai: u8,
    /// The day of the meeting (日).
    pub day: u8,
    /// 1 sunny, 2 cloudy, 3 rain (as the cartridge draws them), 0 unknown.
    pub weather: u8,
    /// Going, as JRA's codes: 1 firm (良), 2 good (稍重), 3 yielding (重), 4 soft (不良), 0 none.
    pub turf: u8,
    pub dirt: u8,
}

/// One race.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Race {
    pub date: Date,
    pub course: u8,
    pub number: u8,
    pub name: String,
    /// Post time, minutes after midnight.
    pub post: u16,
    pub distance: u16,
    /// `true` for dirt.
    pub dirt: bool,
    /// Bet types on sale: 1 win, 2 place, 4 bracket quinella, 8 quinella.
    pub bet_types: u8,
}

/// One runner of a race.
#[derive(Debug, Clone, PartialEq)]
pub struct Runner {
    pub date: Date,
    pub course: u8,
    pub race: u8,
    pub horse: u8,
    pub bracket: u8,
    pub name: String,
    pub jockey: String,
    /// Weight carried, in tenths of a kilogram.
    pub carried: u16,
    /// Body weight in kilograms, 0 unknown.
    pub body_weight: u16,
    pub body_weight_change: i16,
    /// Final win odds, 0 unknown.
    pub win_odds: f32,
    /// Finishing position, 0 for none (scratched, did not finish).
    pub finish: u8,
    pub scratched: bool,
}

/// A bet type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BetType {
    Win,
    Place,
    Bracket,
    Quinella,
}

impl BetType {
    /// The digit the cartridge uses: 1 win, 2 place, 3 bracket quinella, 4 quinella.
    #[must_use]
    pub const fn digit(self) -> u8 {
        match self {
            Self::Win => 1,
            Self::Place => 2,
            Self::Bracket => 3,
            Self::Quinella => 4,
        }
    }

    /// From the cartridge's digit.
    #[must_use]
    pub const fn from_digit(digit: u8) -> Option<Self> {
        match digit {
            1 => Some(Self::Win),
            2 => Some(Self::Place),
            3 => Some(Self::Bracket),
            4 => Some(Self::Quinella),
            _ => None,
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "win" | "1" | "単勝" => Some(Self::Win),
            "place" | "2" | "複勝" => Some(Self::Place),
            "bracket" | "3" | "枠連" | "枠番連勝" => Some(Self::Bracket),
            "quinella" | "4" | "馬連" | "馬番連勝" => Some(Self::Quinella),
            _ => None,
        }
    }
}

/// A payout of 100 yen bet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payout {
    pub date: Date,
    pub course: u8,
    pub race: u8,
    pub kind: BetType,
    /// Horse (win, place), brackets or horses (quinellas), the smaller first.
    pub first: u8,
    pub second: u8,
    pub yen: u32,
}

/// Every race day loaded.
#[derive(Debug, Clone, Default)]
pub struct RaceDb {
    pub meetings: Vec<Meeting>,
    pub races: Vec<Race>,
    pub runners: Vec<Runner>,
    pub payouts: Vec<Payout>,
}

/// Splits a CSV line, with `"..."` fields.
fn fields(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    out.push(field);
    out.into_iter().map(|f| f.trim().to_owned()).collect()
}

/// The rows of a CSV file with a header, as column name -> value.
fn rows(path: &Path) -> Result<Vec<BTreeMap<String, String>>, String> {
    let text = match std::fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes)
            .trim_start_matches('\u{feff}')
            .to_owned(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut lines = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'));
    let Some(header) = lines.next() else {
        return Ok(Vec::new());
    };
    let names: Vec<String> = fields(header)
        .iter()
        .map(|n| n.to_ascii_lowercase())
        .collect();
    Ok(lines
        .map(|line| names.iter().cloned().zip(fields(line)).collect())
        .collect())
}

fn number<T: std::str::FromStr + Default>(row: &BTreeMap<String, String>, key: &str) -> T {
    row.get(key)
        .and_then(|v| v.trim().trim_start_matches('+').parse().ok())
        .unwrap_or_default()
}

fn text(row: &BTreeMap<String, String>, key: &str) -> String {
    row.get(key).cloned().unwrap_or_default()
}

/// Kilograms as tenths (0 for what is not a weight).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn tenths(kilograms: f32) -> u16 {
    (kilograms * 10.0).round().clamp(0.0, 9999.0) as u16
}

/// `hh:mm` as minutes.
fn time(text: &str) -> u16 {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    let value: u16 = digits.parse().unwrap_or(0);
    value / 100 * 60 + value % 100
}

impl RaceDb {
    /// Loads `meetings.csv`, `races.csv`, `runners.csv` and `payouts.csv` from a folder (a
    /// missing file is an empty table).
    ///
    /// # Errors
    ///
    /// A file cannot be read, or a row has no valid date.
    pub fn load(folder: &Path) -> Result<Self, String> {
        let date = |row: &BTreeMap<String, String>, file: &str| {
            Date::parse(&text(row, "date"))
                .ok_or_else(|| format!("{file}: bad date {:?}", row.get("date")))
        };
        let mut db = Self::default();
        for row in rows(&folder.join("meetings.csv"))? {
            db.meetings.push(Meeting {
                date: date(&row, "meetings.csv")?,
                course: number(&row, "course"),
                kai: number(&row, "kai"),
                day: number(&row, "day"),
                weather: number(&row, "weather"),
                turf: number(&row, "turf"),
                dirt: number(&row, "dirt"),
            });
        }
        for row in rows(&folder.join("races.csv"))? {
            let bet_types: u8 = number(&row, "bet_types");
            db.races.push(Race {
                date: date(&row, "races.csv")?,
                course: number(&row, "course"),
                number: number(&row, "race"),
                name: text(&row, "name"),
                post: time(&text(&row, "post")),
                distance: number(&row, "distance"),
                dirt: text(&row, "surface").to_ascii_lowercase().starts_with('d')
                    || text(&row, "surface") == "ダート",
                bet_types: if bet_types == 0 { 15 } else { bet_types },
            });
        }
        for row in rows(&folder.join("runners.csv"))? {
            let carried: f32 = number(&row, "carried");
            db.runners.push(Runner {
                date: date(&row, "runners.csv")?,
                course: number(&row, "course"),
                race: number(&row, "race"),
                horse: number(&row, "horse"),
                bracket: number(&row, "bracket"),
                name: text(&row, "name"),
                jockey: text(&row, "jockey"),
                carried: tenths(carried),
                body_weight: number(&row, "body_weight"),
                body_weight_change: number(&row, "body_weight_change"),
                win_odds: number(&row, "win_odds"),
                finish: number(&row, "finish"),
                scratched: matches!(
                    text(&row, "scratched").to_ascii_lowercase().as_str(),
                    "1" | "yes" | "true" | "取消" | "除外"
                ),
            });
        }
        for row in rows(&folder.join("payouts.csv"))? {
            let Some(kind) = BetType::parse(&text(&row, "type")) else {
                continue;
            };
            let combination: Vec<u8> = text(&row, "combination")
                .split(|c: char| !c.is_ascii_digit())
                .filter_map(|n| n.parse().ok())
                .collect();
            let (first, second) = match combination.as_slice() {
                [a] => (*a, 0),
                [a, b, ..] => ((*a).min(*b), (*a).max(*b)),
                [] => continue,
            };
            db.payouts.push(Payout {
                date: date(&row, "payouts.csv")?,
                course: number(&row, "course"),
                race: number(&row, "race"),
                kind,
                first,
                second,
                yen: number(&row, "yen"),
            });
        }
        Ok(db)
    }

    /// The days with racing, in order.
    #[must_use]
    pub fn days(&self) -> Vec<Date> {
        let mut days: Vec<Date> = self.meetings.iter().map(|m| m.date).collect();
        days.extend(self.races.iter().map(|r| r.date));
        days.sort_unstable();
        days.dedup();
        days
    }

    /// The meetings of a day (at most the cartridge's three courses), by course.
    #[must_use]
    pub fn meetings_on(&self, date: Date) -> Vec<Meeting> {
        let mut meetings: Vec<Meeting> = self
            .meetings
            .iter()
            .filter(|m| m.date == date)
            .cloned()
            .collect();
        // A day known only by its races: a meeting per course raced.
        for race in self.races.iter().filter(|r| r.date == date) {
            if !meetings.iter().any(|m| m.course == race.course) {
                meetings.push(Meeting {
                    date,
                    course: race.course,
                    kai: 1,
                    day: 1,
                    weather: 0,
                    turf: 0,
                    dirt: 0,
                });
            }
        }
        meetings.sort_by_key(|m| m.course);
        meetings.truncate(3);
        meetings
    }

    /// A day's races at a course, by number.
    #[must_use]
    pub fn races_at(&self, date: Date, course: u8) -> Vec<&Race> {
        let mut races: Vec<&Race> = self
            .races
            .iter()
            .filter(|r| r.date == date && r.course == course)
            .collect();
        races.sort_by_key(|r| r.number);
        races
    }

    /// A race's runners, by horse number.
    #[must_use]
    pub fn runners_of(&self, date: Date, course: u8, race: u8) -> Vec<&Runner> {
        let mut runners: Vec<&Runner> = self
            .runners
            .iter()
            .filter(|r| r.date == date && r.course == course && r.race == race)
            .collect();
        runners.sort_by_key(|r| r.horse);
        runners
    }

    /// A race's payouts.
    #[must_use]
    pub fn payouts_of(&self, date: Date, course: u8, race: u8) -> Vec<&Payout> {
        self.payouts
            .iter()
            .filter(|p| p.date == date && p.course == course && p.race == race)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_count_days() {
        let date = Date::parse("1995-05-28").unwrap();
        assert_eq!(Date::from_days(date.days()), date);
        assert_eq!(Date::parse("19700101").unwrap().days(), 0);
        assert_eq!(Date::parse("2026-13-01"), None);
    }

    #[test]
    fn a_folder_loads() {
        let folder = std::env::temp_dir().join(format!("jrapat-db-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("races.csv"),
            "date,course,race,name,post,distance,surface,bet_types\n\
             1995-05-28,5,10,\"Tokyo Yushun, the Derby\",15:40,2400,turf,15\n",
        )
        .unwrap();
        std::fs::write(
            folder.join("runners.csv"),
            "date,course,race,horse,bracket,name,jockey,carried,body_weight,body_weight_change,win_odds,finish,scratched\n\
             1995-05-28,5,10,3,2,Tayasu Tsuyoshi,Kojima,57,480,-2,5.4,1,0\n",
        )
        .unwrap();
        std::fs::write(
            folder.join("payouts.csv"),
            "date,course,race,type,combination,yen\n1995-05-28,5,10,quinella,7-3,2340\n",
        )
        .unwrap();
        let db = RaceDb::load(&folder).unwrap();
        let day = Date::parse("1995-05-28").unwrap();
        assert_eq!(db.days(), vec![day]);
        assert_eq!(db.meetings_on(day).len(), 1);
        let race = db.races_at(day, 5)[0];
        assert_eq!(
            (race.name.as_str(), race.post, race.dirt),
            ("Tokyo Yushun, the Derby", 940, false)
        );
        assert_eq!(db.runners_of(day, 5, 10)[0].carried, 570);
        let payout = db.payouts_of(day, 5, 10)[0];
        assert_eq!(
            (payout.kind, payout.first, payout.second, payout.yen),
            (BetType::Quinella, 3, 7, 2340)
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
