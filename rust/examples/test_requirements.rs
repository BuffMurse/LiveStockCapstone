use livestock_tracker::{Date, Tracker};

fn d(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

fn main() {
    let mut herd = Tracker::new();
    herd.add_animal("A100").unwrap();

    // 1. Animal tags
    assert!(herd.add_animal("a100").is_err());
    assert!(herd.add_animal("").is_err());
    assert!(herd.add_animal("A-100").is_err());
    println!("PASS: Animal tag validation");

    // 2. Unknown animals
    assert!(herd.record_death("B200", d(2026, 3, 1)).is_err());
    println!("PASS: Unknown animal validation");

    // 3. Weight limits
    herd.record_weigh_in("A100", d(2026, 3, 1), 1).unwrap();
    herd.record_weigh_in("A100", d(2026, 3, 1), 3000).unwrap();

    assert!(herd.record_weigh_in("A100", d(2026, 3, 1), 0).is_err());
    assert!(herd.record_weigh_in("A100", d(2026, 3, 1), 3001).is_err());
    println!("PASS: Weight limits");

    // 4. Withdrawal limits
    assert!(herd.record_treatment(
        "A100", d(2026, 3, 2), "Drug A", 366
    ).is_err());
    println!("PASS: Withdrawal limits");

    // 5. Overlapping treatments
    herd.record_treatment(
        "A100", d(2026, 3, 2), "Drug A", 18
    ).unwrap();

    herd.record_treatment(
        "A100", d(2026, 3, 5), "Drug B", 5
    ).unwrap();

    assert!(!herd.is_sellable("A100", d(2026, 3, 19)).unwrap());
    assert!(herd.is_sellable("A100", d(2026, 3, 20)).unwrap());
    println!("PASS: Overlapping treatments");

    // 6. Sale restrictions
    assert!(herd.record_sale("A100", d(2026, 3, 19)).is_err());

    herd.record_sale("A100", d(2026, 3, 20)).unwrap();

    assert!(!herd.is_sellable("A100", d(2026, 3, 21)).unwrap());
    assert!(herd.record_sale("A100", d(2026, 3, 21)).is_err());
    println!("PASS: Sale restrictions");

    // 7. Conflicting events
    assert!(herd.record_death("A100", d(2026, 3, 21)).is_err());
    assert!(herd.record_weigh_in("A100", d(2026, 3, 21), 850).is_err());
    println!("PASS: Conflicting events");

    // 8. Backdated treatments
    assert!(herd.record_treatment(
        "A100", d(2026, 3, 15), "Drug C", 28
    ).is_err());
    println!("PASS: Conflicting backdated treatment");

    // 9. Death records
    herd.add_animal("B200").unwrap();
    herd.record_weigh_in("B200", d(2026, 5, 10), 640).unwrap();

    assert!(herd.record_death("B200", d(2026, 5, 9)).is_err());
    herd.record_death("B200", d(2026, 5, 12)).unwrap();

    assert!(!herd.is_sellable("B200", d(2026, 5, 13)).unwrap());
    println!("PASS: Death records");

    // 10. Herd capacity
    let mut large_herd = Tracker::new();

    for i in 0..500 {
        large_herd.add_animal(&format!("A{i}")).unwrap();
    }

    assert!(large_herd.add_animal("A500").is_err());
    println!("PASS: Maximum herd capacity");

    // 11. Leap year calculation
    let mut leap_herd = Tracker::new();
    leap_herd.add_animal("C300").unwrap();

    leap_herd.record_treatment(
        "C300", d(2024, 2, 28), "Drug A", 2
    ).unwrap();

    assert!(!leap_herd.is_sellable("C300", d(2024, 2, 29)).unwrap());
    assert!(leap_herd.is_sellable("C300", d(2024, 3, 1)).unwrap());
    println!("PASS: Leap year calculation");

    println!("All 11 requirement groups passed.");
}