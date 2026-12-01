use std::error::Error;
use std::fmt;

use crate::Date;

/// Why an operation was refused. A refused operation changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackerError {
    NoSuchDate {
        year: u16,
        month: u8,
        day: u8,
    },
    DateOutOfRange(Date),
    InvalidTag(String),
    InvalidDrugName,
    InvalidWithdrawalDays(u32),
    InvalidWeight(u32),
    DuplicateTag(String),
    HerdFull,
    UnknownAnimal(String),
    /// The event is dated after the animal's sale or death.
    AfterExit {
        exit_date: Date,
    },
    /// The animal already has a sale or death.
    AlreadyExited {
        exit_date: Date,
    },
    /// A sale or death is dated before an event already on record.
    PredatesRecordedEvent {
        latest_date: Date,
    },
    /// A sale is dated before the animal clears withdrawal.
    InWithdrawal {
        clearance_date: Date,
    },
    /// A treatment would make the recorded sale illegal.
    SaleConflict {
        sale_date: Date,
        clearance_date: Date,
    },
}

impl fmt::Display for TrackerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchDate { year, month, day } => {
                write!(f, "no such date: {year:04}-{month:02}-{day:02}")
            }
            Self::DateOutOfRange(date) => {
                write!(f, "date {date} is outside 2020-01-01 to 2035-12-31")
            }
            Self::InvalidTag(tag) => {
                write!(f, "invalid tag {tag:?}: use 1-15 letters or digits")
            }
            Self::InvalidDrugName => write!(f, "drug name must be 1-50 characters"),
            Self::InvalidWithdrawalDays(days) => {
                write!(f, "withdrawal period of {days} days is outside 0-365")
            }
            Self::InvalidWeight(pounds) => {
                write!(f, "weight of {pounds} lb is outside 1-3000")
            }
            Self::DuplicateTag(tag) => write!(f, "tag {tag} has already been added"),
            Self::HerdFull => write!(f, "the herd is limited to 500 animals"),
            Self::UnknownAnimal(tag) => write!(f, "no animal with tag {tag}"),
            Self::AfterExit { exit_date } => write!(
                f,
                "event is dated after the animal's sale or death on {exit_date}"
            ),
            Self::AlreadyExited { exit_date } => write!(
                f,
                "animal already has a sale or death recorded on {exit_date}"
            ),
            Self::PredatesRecordedEvent { latest_date } => write!(
                f,
                "date is before an event already recorded on {latest_date}"
            ),
            Self::InWithdrawal { clearance_date } => {
                write!(f, "animal is not sellable until {clearance_date}")
            }
            Self::SaleConflict {
                sale_date,
                clearance_date,
            } => write!(
                f,
                "treatment conflicts with the sale on {sale_date}: \
                 withdrawal would not clear until {clearance_date}"
            ),
        }
    }
}

impl Error for TrackerError {}
