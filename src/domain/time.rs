use std::{
    iter::Sum,
    ops::{Add, Sub},
};

/// A time of day, stored as minutes since midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeOfDay(u16);

impl TimeOfDay {
    pub const fn new(hour: u16, minute: u16) -> Option<Self> {
        if hour < 24 && minute < 60 {
            Some(Self(hour * 60 + minute))
        } else {
            None
        }
    }

    pub fn minutes_since_midnight(self) -> u16 {
        self.0
    }

    /// Parses a time typed as exactly four digits HHMM, e.g. `1235`.
    pub fn parse_hhmm(input: &str) -> Option<Self> {
        if input.len() != 4 || !input.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Self::new(input[..2].parse().ok()?, input[2..].parse().ok()?)
    }

    /// Parses a pasted time: `HHMM`, `HH:MM` or `H:MM`.
    pub fn parse_pasted(input: &str) -> Option<Self> {
        let Some((hours, minutes)) = input.split_once(':') else {
            return Self::parse_hhmm(input);
        };
        let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        if !(1..=2).contains(&hours.len())
            || minutes.len() != 2
            || !digits(hours)
            || !digits(minutes)
        {
            return None;
        }
        Self::new(hours.parse().ok()?, minutes.parse().ok()?)
    }

    /// Formats the time like `1235`, as typed in the From and To fields.
    pub fn format_hhmm(self) -> String {
        format!("{:02}{:02}", self.0 / 60, self.0 % 60)
    }

    /// Formats the time like `12:35`.
    pub fn format_with_colon(self) -> String {
        format!("{:02}:{:02}", self.0 / 60, self.0 % 60)
    }

    /// The time `minutes` later, or `None` if that is before 00:00 or at
    /// 24:00 or later.
    pub fn checked_add(self, minutes: Minutes) -> Option<Self> {
        let total = i32::from(self.0) + minutes.0;
        u16::try_from(total)
            .ok()
            .and_then(|total| Self::new(total / 60, total % 60))
    }
}

/// A signed amount of time in minutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Minutes(pub i32);

impl Minutes {
    /// Formats a duration like `1h55m`, or `42m` under an hour; zero is `0m`.
    pub fn format_duration(self) -> String {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        if abs < 60 {
            format!("{sign}{abs}m")
        } else {
            format!("{sign}{}h{:02}m", abs / 60, abs % 60)
        }
    }

    /// Formats a balance like `+45m` or `-1h12m`; zero has no sign.
    pub fn format_balance(self) -> String {
        let sign = if self.0 > 0 { "+" } else { "" };
        format!("{sign}{}", self.format_duration())
    }
}

impl Sub for TimeOfDay {
    type Output = Minutes;

    fn sub(self, earlier: Self) -> Minutes {
        Minutes(i32::from(self.0) - i32::from(earlier.0))
    }
}

impl Add for Minutes {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Minutes {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Sum for Minutes {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::default(), Add::add)
    }
}

/// A signed amount of time in seconds, as Moco keeps durations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Seconds(pub i64);

impl Seconds {
    /// Formats the duration as [`Minutes::format_duration`] does, like
    /// `1h05m`, with its seconds when it is not a whole number of minutes,
    /// like `1h05m30s`.
    pub fn format_duration(self) -> String {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        let minutes = Minutes(i32::try_from(abs / 60).unwrap_or(i32::MAX)).format_duration();
        match abs % 60 {
            0 => format!("{sign}{minutes}"),
            seconds => format!("{sign}{minutes}{seconds:02}s"),
        }
    }
}

impl From<Minutes> for Seconds {
    fn from(minutes: Minutes) -> Self {
        Self(i64::from(minutes.0) * 60)
    }
}

impl Sum for Seconds {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self(iter.map(|seconds| seconds.0).sum())
    }
}
