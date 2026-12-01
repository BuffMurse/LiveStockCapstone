use std::fmt;

use crate::TrackerError;

/// A calendar date in the Gregorian calendar.
// Field order matters: the derived ordering compares year, then month, then day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    /// Creates a date, rejecting days that do not exist (such as 2025-02-29).
    ///
    /// The tracker's narrower range of valid dates is checked by its operations.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, TrackerError> {
        if (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day) {
            Ok(Self { year, month, day })
        } else {
            Err(TrackerError::NoSuchDate { year, month, day })
        }
    }

    pub fn year(self) -> u16 {
        self.year
    }

    pub(crate) fn plus_days(self, days: u32) -> Self {
        (0..days).fold(self, |date, _| date.next_day())
    }

    fn next_day(self) -> Self {
        if self.day < days_in_month(self.year, self.month) {
            Self {
                day: self.day + 1,
                ..self
            }
        } else if self.month < 12 {
            Self {
                month: self.month + 1,
                day: 1,
                ..self
            }
        } else {
            Self {
                year: self.year + 1,
                month: 1,
                day: 1,
            }
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// `month` must be in `1..=12`.
fn days_in_month(year: u16, month: u8) -> u8 {
    let leap_year =
        year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap_year => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
