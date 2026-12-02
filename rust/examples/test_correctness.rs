use livestock_tracker::{Date, Tracker};

fn main() {
    let mut tracker = Tracker::new();

    tracker.add_animal("A100").unwrap();

    tracker.record_treatment(
        "A100",
        Date::new(2035, 12, 31).unwrap(),
        "Drug A",
        10
    ).unwrap();

    println!(
        "Sellable January 9: {:?}",
        tracker.is_sellable("A100", Date::new(2036, 1, 9).unwrap())
    );

    println!(
        "Sellable January 10: {:?}",
        tracker.is_sellable("A100", Date::new(2036, 1, 10).unwrap())
    );
}