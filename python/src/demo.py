"""Short demonstration of the livestock tracker."""

from collections.abc import Callable
from datetime import date

from livestock import Herd, LivestockError


def attempt(label: str, operation: Callable[..., None], *args: object) -> None:
    """Run an operation and report whether it was accepted."""
    try:
        operation(*args)
    except LivestockError as error:
        print(f"REJECTED  {label}: {error}")
    else:
        print(f"OK        {label}")


def main() -> None:
    herd = Herd()

    attempt("add A100", herd.add_animal, "A100")
    attempt("add a100 again", herd.add_animal, "a100")
    attempt("weigh in A100", herd.record_weigh_in, "A100", date(2026, 3, 1), 850)

    # Overlapping treatments: the later clearance date (March 20) applies.
    attempt(
        "treat A100, 18 days",
        herd.record_treatment, "A100", date(2026, 3, 2), "Penicillin", 18,
    )
    attempt(
        "treat A100, 5 days",
        herd.record_treatment, "A100", date(2026, 3, 5), "Ivermectin", 5,
    )
    for day in (date(2026, 3, 19), date(2026, 3, 20)):
        print(f"          sellable on {day}? {herd.is_sellable('A100', day)}")

    attempt("sell A100 early", herd.record_sale, "A100", date(2026, 3, 19))
    attempt("sell A100 on clearance", herd.record_sale, "A100", date(2026, 3, 20))
    print(f"          sellable after sale? {herd.is_sellable('A100', date(2026, 4, 1))}")

    attempt(
        "weigh in after sale",
        herd.record_weigh_in, "A100", date(2026, 3, 21), 900,
    )
    attempt(
        "backdated conflicting treatment",
        herd.record_treatment, "A100", date(2026, 3, 15), "Oxytetracycline", 28,
    )
    attempt("death after sale", herd.record_death, "A100", date(2026, 3, 20))

    attempt("add B200", herd.add_animal, "B200")
    attempt("weigh in B200", herd.record_weigh_in, "B200", date(2026, 5, 10), 640)
    attempt("death before weigh-in", herd.record_death, "B200", date(2026, 5, 9))
    attempt("death of B200", herd.record_death, "B200", date(2026, 5, 12))

    attempt("event for unknown animal", herd.record_death, "C300", date(2026, 5, 1))
    attempt("invalid weight", herd.record_weigh_in, "B200", date(2026, 5, 11), 0)


if __name__ == "__main__":
    main()
