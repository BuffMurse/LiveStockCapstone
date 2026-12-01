"""In-memory tracker for livestock treatments and withdrawal periods.

Tags are matched without regard to capitalization. Every operation validates
all of its input and checks all rules before changing anything, so a call that
raises leaves the records as they were.
"""

from __future__ import annotations

import datetime as dt
import re
from dataclasses import dataclass, field

__all__ = [
    "DuplicateAnimalError",
    "EventOrderError",
    "Herd",
    "HerdFullError",
    "InvalidInputError",
    "LivestockError",
    "NotSellableError",
    "SaleConflictError",
    "UnknownAnimalError",
]

MAX_ANIMALS = 500
MAX_DRUG_NAME_LENGTH = 50
MAX_WITHDRAWAL_DAYS = 365
MIN_WEIGHT_LB = 1
MAX_WEIGHT_LB = 3000
FIRST_EVENT_DATE = dt.date(2020, 1, 1)
LAST_EVENT_DATE = dt.date(2035, 12, 31)

_TAG_PATTERN = re.compile(r"[A-Za-z0-9]{1,15}")


class LivestockError(Exception):
    """Base class for every error raised by this library."""


class InvalidInputError(LivestockError, ValueError):
    """An argument has the wrong type or is outside its limits."""


class UnknownAnimalError(LivestockError):
    """No animal has the given tag."""


class DuplicateAnimalError(LivestockError):
    """The tag already belongs to an animal."""


class HerdFullError(LivestockError):
    """The herd already holds the maximum number of animals."""


class EventOrderError(LivestockError):
    """An event conflicts with the animal's timeline, sale, or death."""


class NotSellableError(LivestockError):
    """The animal cannot be sold on the requested date."""


class SaleConflictError(LivestockError):
    """A backdated treatment would make a recorded sale illegal."""

    def __init__(
        self,
        tag: str,
        drug: str,
        treatment_date: dt.date,
        clearance_date: dt.date,
        sale_date: dt.date,
    ) -> None:
        super().__init__(
            f"treatment of {tag} with {drug!r} on {treatment_date} would not "
            f"clear until {clearance_date}, but a sale is recorded on {sale_date}"
        )
        self.tag = tag
        self.drug = drug
        self.treatment_date = treatment_date
        self.clearance_date = clearance_date
        self.sale_date = sale_date


@dataclass(frozen=True)
class _Treatment:
    date: dt.date
    drug: str
    withdrawal_days: int

    @property
    def clearance_date(self) -> dt.date:
        """First date on which this treatment permits a sale."""
        return self.date + dt.timedelta(days=self.withdrawal_days)


@dataclass(frozen=True)
class _WeighIn:
    date: dt.date
    weight_lb: int


@dataclass(frozen=True)
class _Sale:
    date: dt.date


@dataclass(frozen=True)
class _Death:
    date: dt.date


@dataclass
class _Animal:
    tag: str
    treatments: list[_Treatment] = field(default_factory=list)
    weigh_ins: list[_WeighIn] = field(default_factory=list)
    # A single slot, so an animal can never have both a sale and a death.
    exit: _Sale | _Death | None = None

    def is_sellable(self, date: dt.date) -> bool:
        return self.exit is None and all(
            date >= treatment.clearance_date for treatment in self.treatments
        )

    def require_not_exited_before(self, date: dt.date) -> None:
        """Reject an event dated after the animal's sale or death."""
        if self.exit is not None and date > self.exit.date:
            raise EventOrderError(
                f"{date} is after the {_describe(self.exit)} of {self.tag}"
            )

    def require_can_exit_on(self, date: dt.date) -> None:
        """Reject a second sale or death, or one that predates another event."""
        if self.exit is not None:
            raise EventOrderError(
                f"{self.tag} already has a {_describe(self.exit)}"
            )
        dates = [t.date for t in self.treatments] + [w.date for w in self.weigh_ins]
        latest = max(dates, default=None)
        if latest is not None and date < latest:
            raise EventOrderError(
                f"{date} is before an event recorded for {self.tag} on {latest}"
            )


class Herd:
    """A collection of up to 500 animals and their event records."""

    def __init__(self) -> None:
        self._animals: dict[str, _Animal] = {}

    def add_animal(self, tag: str) -> None:
        """Add an animal with a unique ear tag of 1-15 ASCII letters or digits."""
        key = _tag_key(tag)
        if key in self._animals:
            raise DuplicateAnimalError(
                f"tag {tag!r} is already used by {self._animals[key].tag!r}"
            )
        if len(self._animals) >= MAX_ANIMALS:
            raise HerdFullError(f"the herd is limited to {MAX_ANIMALS} animals")
        self._animals[key] = _Animal(tag)

    def record_treatment(
        self, tag: str, date: dt.date, drug: str, withdrawal_days: int
    ) -> None:
        """Record a drug treatment and its withdrawal period in days.

        A treatment may be backdated for a sold animal only if it would have
        cleared by the sale date.
        """
        animal = self._find(tag)
        _check_event_date(date)
        _check_drug(drug)
        _check_int("withdrawal_days", withdrawal_days, 0, MAX_WITHDRAWAL_DAYS)
        animal.require_not_exited_before(date)

        treatment = _Treatment(date, drug, withdrawal_days)
        if (
            isinstance(animal.exit, _Sale)
            and treatment.clearance_date > animal.exit.date
        ):
            raise SaleConflictError(
                animal.tag,
                drug,
                date,
                treatment.clearance_date,
                animal.exit.date,
            )
        animal.treatments.append(treatment)

    def record_weigh_in(self, tag: str, date: dt.date, weight_lb: int) -> None:
        """Record a weight in whole pounds."""
        animal = self._find(tag)
        _check_event_date(date)
        _check_int("weight_lb", weight_lb, MIN_WEIGHT_LB, MAX_WEIGHT_LB)
        animal.require_not_exited_before(date)
        animal.weigh_ins.append(_WeighIn(date, weight_lb))

    def record_sale(self, tag: str, date: dt.date) -> None:
        """Record the sale of an animal that is sellable on ``date``."""
        animal = self._find(tag)
        _check_event_date(date)
        animal.require_can_exit_on(date)
        if not animal.is_sellable(date):
            # The animal has no sale or death, so a withdrawal period applies.
            clearance = max(t.clearance_date for t in animal.treatments)
            raise NotSellableError(
                f"{animal.tag} cannot be sold on {date}; "
                f"it is in withdrawal until {clearance}"
            )
        animal.exit = _Sale(date)

    def record_death(self, tag: str, date: dt.date) -> None:
        """Record the death of an animal."""
        animal = self._find(tag)
        _check_event_date(date)
        animal.require_can_exit_on(date)
        animal.exit = _Death(date)

    def is_sellable(self, tag: str, date: dt.date) -> bool:
        """Return whether the animal can be sold as far as ``date`` is concerned.

        False if the animal has been sold or has died (on any date), or if
        ``date`` precedes the clearance date of any recorded treatment. This is
        not limited to the event date range, because a clearance date can fall
        after it.
        """
        animal = self._find(tag)
        _check_date(date)
        return animal.is_sellable(date)

    def _find(self, tag: str) -> _Animal:
        try:
            return self._animals[_tag_key(tag)]
        except KeyError:
            raise UnknownAnimalError(f"no animal has tag {tag!r}") from None


def _describe(event: _Sale | _Death) -> str:
    kind = "sale" if isinstance(event, _Sale) else "death"
    return f"{kind} on {event.date}"


def _tag_key(tag: str) -> str:
    """Validate a tag and return its case-insensitive lookup key."""
    if not isinstance(tag, str) or not _TAG_PATTERN.fullmatch(tag):
        raise InvalidInputError(f"tag must be 1-15 letters or digits, not {tag!r}")
    return tag.upper()


def _check_date(date: dt.date) -> None:
    # datetime is a subclass of date, but the two cannot be ordered together.
    if not isinstance(date, dt.date) or isinstance(date, dt.datetime):
        raise InvalidInputError(f"date must be a datetime.date, not {date!r}")


def _check_event_date(date: dt.date) -> None:
    _check_date(date)
    if not FIRST_EVENT_DATE <= date <= LAST_EVENT_DATE:
        raise InvalidInputError(
            f"event date must be from {FIRST_EVENT_DATE} through "
            f"{LAST_EVENT_DATE}, not {date}"
        )


def _check_drug(drug: str) -> None:
    if not isinstance(drug, str) or not 1 <= len(drug) <= MAX_DRUG_NAME_LENGTH:
        raise InvalidInputError(
            f"drug must be a string of 1-{MAX_DRUG_NAME_LENGTH} characters, "
            f"not {drug!r}"
        )


def _check_int(name: str, value: int, low: int, high: int) -> None:
    # bool is a subclass of int, so it has to be excluded explicitly.
    if not isinstance(value, int) or isinstance(value, bool) or not low <= value <= high:
        raise InvalidInputError(
            f"{name} must be a whole number from {low} to {high}, not {value!r}"
        )
