//! In-memory tracking of livestock treatments and withdrawal periods.

mod date;
mod error;

use std::collections::HashMap;
use std::ops::RangeInclusive;

pub use date::Date;
pub use error::TrackerError;

const MAX_ANIMALS: usize = 500;
const TAG_LENGTH: RangeInclusive<usize> = 1..=15;
const DRUG_NAME_LENGTH: RangeInclusive<usize> = 1..=50;
const MAX_WITHDRAWAL_DAYS: u32 = 365;
const WEIGHT_LB: RangeInclusive<u32> = 1..=3000;
const EVENT_YEARS: RangeInclusive<u16> = 2020..=2035;

/// Something that happened to an animal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Treatment {
        date: Date,
        drug: String,
        withdrawal_days: u32,
    },
    WeighIn {
        date: Date,
        weight_lb: u32,
    },
    Sale {
        date: Date,
    },
    Death {
        date: Date,
    },
}

impl Event {
    pub fn date(&self) -> Date {
        match *self {
            Self::Treatment { date, .. }
            | Self::WeighIn { date, .. }
            | Self::Sale { date }
            | Self::Death { date } => date,
        }
    }
}

#[derive(Debug, Default)]
struct Animal {
    /// In the order recorded, which is not necessarily date order.
    events: Vec<Event>,
}

impl Animal {
    fn sale_date(&self) -> Option<Date> {
        self.events.iter().find_map(|event| match *event {
            Event::Sale { date } => Some(date),
            _ => None,
        })
    }

    /// The date of the sale or death, if either has happened.
    fn exit_date(&self) -> Option<Date> {
        self.events.iter().find_map(|event| match *event {
            Event::Sale { date } | Event::Death { date } => Some(date),
            _ => None,
        })
    }

    /// The latest clearance date across all treatments.
    fn clearance_date(&self) -> Option<Date> {
        self.events
            .iter()
            .filter_map(|event| match *event {
                Event::Treatment {
                    date,
                    withdrawal_days,
                    ..
                } => Some(date.plus_days(withdrawal_days)),
                _ => None,
            })
            .max()
    }

    /// Checks that a treatment or weigh-in is not dated after a sale or death.
    fn check_not_after_exit(&self, date: Date) -> Result<(), TrackerError> {
        match self.exit_date() {
            Some(exit_date) if date > exit_date => Err(TrackerError::AfterExit { exit_date }),
            _ => Ok(()),
        }
    }

    /// Checks that a sale or death on `date` fits the existing history.
    fn check_can_exit(&self, date: Date) -> Result<(), TrackerError> {
        if let Some(exit_date) = self.exit_date() {
            return Err(TrackerError::AlreadyExited { exit_date });
        }
        match self.events.iter().map(Event::date).max() {
            Some(latest_date) if date < latest_date => {
                Err(TrackerError::PredatesRecordedEvent { latest_date })
            }
            _ => Ok(()),
        }
    }
}

/// Records for a herd of up to 500 animals.
///
/// Tags are matched without regard to capitalization.
#[derive(Debug, Default)]
pub struct Tracker {
    /// Keyed by uppercased tag.
    animals: HashMap<String, Animal>,
}

impl Tracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_animal(&mut self, tag: &str) -> Result<(), TrackerError> {
        let key = tag_key(tag)?;
        if self.animals.contains_key(&key) {
            return Err(TrackerError::DuplicateTag(tag.to_owned()));
        }
        if self.animals.len() >= MAX_ANIMALS {
            return Err(TrackerError::HerdFull);
        }
        self.animals.insert(key, Animal::default());
        Ok(())
    }

    pub fn record_treatment(
        &mut self,
        tag: &str,
        date: Date,
        drug: &str,
        withdrawal_days: u32,
    ) -> Result<(), TrackerError> {
        check_date(date)?;
        if !DRUG_NAME_LENGTH.contains(&drug.chars().count()) {
            return Err(TrackerError::InvalidDrugName);
        }
        if withdrawal_days > MAX_WITHDRAWAL_DAYS {
            return Err(TrackerError::InvalidWithdrawalDays(withdrawal_days));
        }

        let animal = self.animal_mut(tag)?;
        animal.check_not_after_exit(date)?;
        if let Some(sale_date) = animal.sale_date() {
            let clearance_date = date.plus_days(withdrawal_days);
            if clearance_date > sale_date {
                return Err(TrackerError::SaleConflict {
                    sale_date,
                    clearance_date,
                });
            }
        }

        animal.events.push(Event::Treatment {
            date,
            drug: drug.to_owned(),
            withdrawal_days,
        });
        Ok(())
    }

    pub fn record_weigh_in(
        &mut self,
        tag: &str,
        date: Date,
        weight_lb: u32,
    ) -> Result<(), TrackerError> {
        check_date(date)?;
        if !WEIGHT_LB.contains(&weight_lb) {
            return Err(TrackerError::InvalidWeight(weight_lb));
        }

        let animal = self.animal_mut(tag)?;
        animal.check_not_after_exit(date)?;

        animal.events.push(Event::WeighIn { date, weight_lb });
        Ok(())
    }

    pub fn record_sale(&mut self, tag: &str, date: Date) -> Result<(), TrackerError> {
        check_date(date)?;

        let animal = self.animal_mut(tag)?;
        animal.check_can_exit(date)?;
        if let Some(clearance_date) = animal.clearance_date()
            && date < clearance_date
        {
            return Err(TrackerError::InWithdrawal { clearance_date });
        }

        animal.events.push(Event::Sale { date });
        Ok(())
    }

    pub fn record_death(&mut self, tag: &str, date: Date) -> Result<(), TrackerError> {
        check_date(date)?;

        let animal = self.animal_mut(tag)?;
        animal.check_can_exit(date)?;

        animal.events.push(Event::Death { date });
        Ok(())
    }

    /// Whether the animal is unsold, alive, and clear of every withdrawal
    /// period on `date`.
    ///
    /// This does not consider weigh-ins: [`Tracker::record_sale`] also refuses
    /// a date earlier than any recorded event.
    pub fn is_sellable(&self, tag: &str, date: Date) -> Result<bool, TrackerError> {
        check_date(date)?;

        let animal = self.animal(tag)?;
        Ok(animal.exit_date().is_none()
            && animal
                .clearance_date()
                .is_none_or(|clearance_date| date >= clearance_date))
    }

    /// The animal's events, in the order they were recorded.
    pub fn history(&self, tag: &str) -> Result<&[Event], TrackerError> {
        Ok(&self.animal(tag)?.events)
    }

    fn animal(&self, tag: &str) -> Result<&Animal, TrackerError> {
        self.animals
            .get(&tag_key(tag)?)
            .ok_or_else(|| TrackerError::UnknownAnimal(tag.to_owned()))
    }

    fn animal_mut(&mut self, tag: &str) -> Result<&mut Animal, TrackerError> {
        self.animals
            .get_mut(&tag_key(tag)?)
            .ok_or_else(|| TrackerError::UnknownAnimal(tag.to_owned()))
    }
}

/// Validates a tag and converts it to its lookup key.
fn tag_key(tag: &str) -> Result<String, TrackerError> {
    if TAG_LENGTH.contains(&tag.len()) && tag.bytes().all(|b| b.is_ascii_alphanumeric()) {
        Ok(tag.to_ascii_uppercase())
    } else {
        Err(TrackerError::InvalidTag(tag.to_owned()))
    }
}

fn check_date(date: Date) -> Result<(), TrackerError> {
    if EVENT_YEARS.contains(&date.year()) {
        Ok(())
    } else {
        Err(TrackerError::DateOutOfRange(date))
    }
}
