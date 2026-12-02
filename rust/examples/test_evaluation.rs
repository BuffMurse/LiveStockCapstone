use livestock_tracker::{Date, Tracker};

fn main() {
    let mut tracker = Tracker::new();

    tracker.add_animal("A100").unwrap();

    tracker.record_treatment(
        "A100", Date::new(2026, 3, 2).unwrap(), "Drug A", 18
    ).unwrap();

    tracker.record_treatment(
        "A100", Date::new(2026, 3, 5).unwrap(), "Drug B", 5
    ).unwrap();

    let clearance_dates = [
        ("Drug A", Date::new(2026, 3, 20).unwrap()),
        ("Drug B", Date::new(2026, 3, 10).unwrap()),
    ];

    for day in [19, 20] {
        println!("\nMarch {day}:");

        let latest = clearance_dates.iter()
            .map(|(drug, clearance)| {
                println!("Checking: {drug}");
                *clearance
            })
            .max()
            .unwrap();

        println!("Latest clearance: {latest}");

        println!(
            "Sellable: {}",
            tracker.is_sellable(
                "A100",
                Date::new(2026, 3, day).unwrap()
            ).unwrap()
        );
    }
}