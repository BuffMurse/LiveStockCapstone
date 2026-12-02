use livestock_tracker::{Date, Tracker};

fn main() {
    let mut tracker = Tracker::new();

    tracker.add_animal("A100").unwrap();

    let history = tracker.history("A100").unwrap();

    println!("{:?}", history);

    tracker.record_weigh_in(
        "A100",
        Date::new(2026, 3, 1).unwrap(),
        850
    ).unwrap();
}