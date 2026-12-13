//! The file format: the YAML layout and its mapping to the domain.

use std::collections::BTreeMap;

use jiff::civil::Date;
use serde::{Deserialize, Deserializer};

use super::SCHEMA_VERSION;
use crate::domain::{Day, Extent, Minutes, PartOfDay, Period, PeriodType, TimeOfDay, Timesheet};

/// Writes the timesheet as YAML, starting with the schema version. Dates,
/// times and text are always double-quoted, so YAML 1.1 readers don't take
/// `08:45` for a number or `2026-11-02` for a timestamp. Days with only empty
/// periods and without a day note are not written, and every written day gets
/// its regular expected working time, so a new day stores the default.
pub(super) fn to_yaml(timesheet: &Timesheet) -> String {
    let header = format!("schema_version: {SCHEMA_VERSION}\n");
    let days: Vec<_> = timesheet
        .days
        .iter()
        .filter(|(_, day)| day.has_content())
        .collect();
    if days.is_empty() {
        return format!("{header}days: {{}}\n");
    }
    let mut out = format!("{header}days:\n");
    for (date, day) in days {
        // A day with only a day note has no periods; a bare `periods:` would be null.
        let periods = if day.periods.is_empty() { " []" } else { "" };
        out += &format!(
            "  \"{date}\":\n    regular_expected_working_time_in_minutes: {}\n    notes: {}\n    periods:{periods}\n",
            day.regular_expected_working_time().0,
            yaml_text(day.day_note.as_deref()),
        );
        for period in &day.periods {
            out += &format!(
                "      - from: {}\n        to: {}\n        part_of_day: {}\n        project: {}\n        notes: {}\n        type: {}\n",
                yaml_time(period.from()),
                yaml_time(period.to()),
                period.part_of_day().map_or("null", part_of_day_name),
                yaml_text(period.project.as_deref()),
                yaml_text(period.notes.as_deref()),
                period.period_type.name(),
            );
        }
    }
    out
}

fn yaml_time(time: Option<TimeOfDay>) -> String {
    time.map_or("null".to_owned(), |t| {
        format!("\"{}\"", format_stored_time(t))
    })
}

/// Returns a double-quoted YAML string, or `null`.
fn yaml_text(text: Option<&str>) -> String {
    let Some(text) = text else {
        return "null".to_owned();
    };
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => quoted += "\\\"",
            '\\' => quoted += "\\\\",
            '\n' => quoted += "\\n",
            '\r' => quoted += "\\r",
            '\t' => quoted += "\\t",
            c if c.is_control() => quoted += &format!("\\u{:04x}", u32::from(c)),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

/// The stored name of each part of day.
const PART_OF_DAY_NAMES: [(PartOfDay, &str); 3] = [
    (PartOfDay::FullDay, "full_day"),
    (PartOfDay::FirstHalf, "first_half"),
    (PartOfDay::SecondHalf, "second_half"),
];

fn part_of_day_name(part_of_day: PartOfDay) -> &'static str {
    PART_OF_DAY_NAMES
        .iter()
        .find(|(p, _)| *p == part_of_day)
        .map(|(_, name)| *name)
        .expect("every part of day has a name")
}

fn part_of_day_from_name(name: &str) -> Option<PartOfDay> {
    PART_OF_DAY_NAMES
        .iter()
        .find(|(_, n)| *n == name)
        .map(|(p, _)| *p)
}

/// The timesheet file as it is written in YAML.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FileModel {
    /// Already checked by `check_schema_version`.
    #[serde(default, rename = "schema_version")]
    _schema_version: Option<u64>,
    #[serde(default)]
    days: BTreeMap<Date, DayModel>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DayModel {
    regular_expected_working_time_in_minutes: i32,
    #[serde(default, rename = "notes", deserialize_with = "empty_as_none")]
    day_note: Option<String>,
    #[serde(default)]
    periods: Vec<PeriodModel>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PeriodModel {
    #[serde(default, deserialize_with = "empty_as_none")]
    from: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    to: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    part_of_day: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    project: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    notes: Option<String>,
    #[serde(rename = "type")]
    period_type: String,
}

fn empty_as_none<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<String>::deserialize(d)?.filter(|s| !s.is_empty()))
}

/// Formats a time in the stored format `HH:MM`.
fn format_stored_time(time: TimeOfDay) -> String {
    let minutes = time.minutes_since_midnight();
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Parses the stored time format `HH:MM`.
fn parse_stored_time(s: &str) -> Option<TimeOfDay> {
    let (h, m) = s.split_once(':')?;
    if h.len() != 2 || m.len() != 2 {
        return None;
    }
    TimeOfDay::new(h.parse().ok()?, m.parse().ok()?)
}

impl FileModel {
    /// Returns the timesheet the file describes, or why it is invalid.
    pub(super) fn into_timesheet(self) -> Result<Timesheet, String> {
        let mut days = BTreeMap::new();
        for (date, day) in self.days {
            let periods = day
                .periods
                .into_iter()
                .map(|p| p.into_period().map_err(|e| format!("{date}: {e}")))
                .collect::<Result<_, _>>()?;
            days.insert(
                date,
                Day {
                    regular_expected_working_time: Some(Minutes(
                        day.regular_expected_working_time_in_minutes,
                    )),
                    day_note: day.day_note,
                    periods,
                },
            );
        }
        Ok(Timesheet { days })
    }
}

impl PeriodModel {
    fn into_period(self) -> Result<Period, String> {
        let time = |s: Option<String>| match s {
            None => Ok(None),
            Some(s) => parse_stored_time(&s)
                .map(Some)
                .ok_or_else(|| format!("invalid time {s:?}, expected HH:MM")),
        };
        let part_of_day = self
            .part_of_day
            .map(|name| {
                part_of_day_from_name(&name).ok_or_else(|| format!("unknown part of day {name:?}"))
            })
            .transpose()?;
        let extent = match (part_of_day, self.from, self.to) {
            (None, from, to) => Extent::FromTo {
                from: time(from)?,
                to: time(to)?,
            },
            (Some(part), None, None) => Extent::PartOfDay(part),
            (Some(_), _, _) => Err("a period with a part of day has no from and to")?,
        };
        Ok(Period {
            extent,
            project: self.project,
            notes: self.notes,
            period_type: PeriodType::from_name(&self.period_type)
                .ok_or_else(|| format!("unknown period type {:?}", self.period_type))?,
        })
    }
}
