use livestock_tracker::{Date, Tracker, Event, TrackerError};
fn date(y:u16,m:u8,d:u8)->Date { Date::new(y,m,d).unwrap() }
fn d(day:u8)->Date { date(2026,3,day) }
fn unchanged(h:&Tracker, tag:&str, before:&[Event]) { assert_eq!(h.history(tag).unwrap(),before); }
fn main() {
    let mut h=Tracker::new(); h.add_animal("A").unwrap(); h.add_animal(&"B".repeat(15)).unwrap();
    for tag in ["", &"C".repeat(16), "A-1", "a"] { assert!(h.add_animal(tag).is_err()); }
    assert!(h.record_death("Missing", d(1)).is_err()); assert!(h.history("A").unwrap().is_empty());
    println!("PASS R1/R9: tag boundaries, invalid tags, duplicate and unknown animal");
    for name in ["", &"D".repeat(51)] { assert!(h.record_treatment("A",d(1),name,0).is_err()); assert!(h.history("A").unwrap().is_empty()); }
    assert!(h.record_treatment("A",d(1),"Drug",366).is_err()); assert!(h.history("A").unwrap().is_empty());
    h.record_treatment("A",d(1),"D",0).unwrap(); h.record_treatment("A",d(2),&"D".repeat(50),365).unwrap();
    assert_eq!(h.history("A").unwrap(), &[Event::Treatment{date:d(1),drug:"D".into(),withdrawal_days:0},Event::Treatment{date:d(2),drug:"D".repeat(50),withdrawal_days:365}]);
    assert!(!h.is_sellable("A",date(2027,3,1)).unwrap()); assert!(h.is_sellable("A",date(2027,3,2)).unwrap());
    println!("PASS R2/R3/R4/R5: stored treatment fields and withdrawal/name boundaries");
    let before=h.history("A").unwrap().to_vec();
    for w in [0,3001] { assert!(h.record_weigh_in("A",d(1),w).is_err()); unchanged(&h,"A",&before); }
    for dt in [date(2019,12,31),date(2036,1,1)] { assert!(h.record_weigh_in("A",dt,1).is_err()); unchanged(&h,"A",&before); }
    assert!(Date::new(2025,2,29).is_err());
    h.record_weigh_in("A",date(2020,1,1),1).unwrap(); h.record_weigh_in("A",date(2035,12,31),3000).unwrap();
    assert_eq!(&h.history("A").unwrap()[2..], &[Event::WeighIn{date:date(2020,1,1),weight_lb:1}, Event::WeighIn{date:date(2035,12,31),weight_lb:3000}]);
    println!("PASS input limits: weight and event-date endpoints; invalid state unchanged");
    let mut h=Tracker::new(); h.add_animal("A").unwrap(); h.add_animal("B").unwrap();
    h.record_treatment("A",d(2),"Drug A",18).unwrap(); h.record_treatment("A",d(5),"Drug B",5).unwrap();
    let before=h.history("A").unwrap().to_vec(); assert!(h.record_sale("A",d(19)).is_err()); unchanged(&h,"A",&before);
    h.record_sale("A",d(20)).unwrap(); assert_eq!(h.history("A").unwrap().last(),Some(&Event::Sale{date:d(20)}));
    let before=h.history("A").unwrap().to_vec();
    assert!(matches!(h.record_treatment("A",d(15),"Drug C",28),Err(TrackerError::SaleConflict{..}))); unchanged(&h,"A",&before);
    assert!(h.record_weigh_in("A",d(21),850).is_err()); unchanged(&h,"A",&before);
    assert!(h.record_death("A",d(21)).is_err()); unchanged(&h,"A",&before);
    assert!(h.record_sale("A",d(21)).is_err()); unchanged(&h,"A",&before); assert!(!h.is_sellable("A",d(21)).unwrap());
    println!("PASS R6/R7/R8/R10/R12: sale and conflict rejection preserve state");
    h.record_weigh_in("B",d(10),640).unwrap(); let before=h.history("B").unwrap().to_vec();
    assert!(h.record_sale("B",d(9)).is_err()); unchanged(&h,"B",&before);
    assert!(h.record_death("B",d(9)).is_err()); unchanged(&h,"B",&before);
    println!("OBSERVATION: sellable before later weigh-in: {}",h.is_sellable("B",d(9)).unwrap());
    h.record_death("B",d(12)).unwrap(); assert_eq!(h.history("B").unwrap().last(),Some(&Event::Death{date:d(12)}));
    let before=h.history("B").unwrap().to_vec();
    assert!(h.record_death("B",d(13)).is_err()); unchanged(&h,"B",&before);
    assert!(h.record_sale("B",d(13)).is_err()); unchanged(&h,"B",&before);
    assert!(h.record_treatment("B",d(13),"Drug",0).is_err()); unchanged(&h,"B",&before);
    assert!(h.record_weigh_in("B",d(13),850).is_err()); unchanged(&h,"B",&before); assert!(!h.is_sellable("B",d(13)).unwrap());
    println!("PASS R2/R7/R10/R11/R12: death, chronology, duplicate exit and unchanged state");
    let mut h=Tracker::new(); for i in 0..500 { h.add_animal(&format!("A{i}")).unwrap(); }
    assert!(h.add_animal("A500").is_err()); assert!(h.history("A500").is_err());
    for i in 0..500 { assert!(h.history(&format!("A{i}")).unwrap().is_empty()); }
    println!("PASS herd capacity: 500 accepted, 501st rejected without mutation");
    println!("All supplemental Rust groups passed.");
}
