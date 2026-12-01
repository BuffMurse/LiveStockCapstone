use livestock_tracker::{Date, Tracker, TrackerError};

fn main() -> Result<(), TrackerError> {
    let mut tracker = Tracker::new();

    tracker.add_animal("A100")?;
    report("Add a100 again", tracker.add_animal("a100"));

    tracker.record_weigh_in("A100", Date::new(2026, 3, 1)?, 850)?;
    tracker.record_treatment("A100", Date::new(2026, 3, 2)?, "Oxytetracycline", 28)?;
    tracker.record_treatment("A100", Date::new(2026, 3, 10)?, "Penicillin", 10)?;

    // The earlier treatment clears later (March 30), so it governs.
    let day_before = Date::new(2026, 3, 29)?;
    let clearance = Date::new(2026, 3, 30)?;
    for date in [day_before, clearance] {
        println!("Sellable on {date}? {}", tracker.is_sellable("A100", date)?);
    }

    report(
        "Sell during withdrawal",
        tracker.record_sale("A100", day_before),
    );
    report(
        "Sell on clearance date",
        tracker.record_sale("A100", clearance),
    );
    report(
        "Backdate a conflicting treatment",
        tracker.record_treatment("A100", Date::new(2026, 3, 25)?, "Ceftiofur", 14),
    );
    report(
        "Weigh after the sale",
        tracker.record_weigh_in("A100", Date::new(2026, 4, 1)?, 900),
    );
    report(
        "Record death after the sale",
        tracker.record_death("A100", clearance),
    );
    println!(
        "Sellable after sale? {}",
        tracker.is_sellable("A100", clearance)?
    );

    println!("\nHistory for A100:");
    for event in tracker.history("A100")? {
        println!("  {event:?}");
    }

    Ok(())
}

fn report(action: &str, result: Result<(), TrackerError>) {
    match result {
        Ok(()) => println!("{action}: recorded"),
        Err(error) => println!("{action}: rejected ({error})"),
    }
}
