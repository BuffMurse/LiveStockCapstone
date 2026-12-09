use livestock_tracker::{Date, Tracker};
use std::time::Instant;
fn d(m:u8,day:u8)->Date {Date::new(2026,m,day).unwrap()}
fn main(){
    let mut builds=Vec::new(); let mut queries=Vec::new();
    for trial in 1..=5 {
        let start=Instant::now(); let mut herd=Tracker::new();
        for i in 0..500 { let tag=format!("A{i}"); herd.add_animal(&tag).unwrap(); for day in 1..=20 {herd.record_treatment(&tag,d(3,day),"Drug",5).unwrap();} }
        let build=start.elapsed().as_secs_f64()*1000.0;
        let start=Instant::now(); let mut accepted=0;
        for day in [d(3,10),d(4,1)] { for i in 0..500 { if herd.is_sellable(&format!("A{i}"),day).unwrap() {accepted+=1;} } }
        let query=start.elapsed().as_secs_f64()*1000.0; assert_eq!(accepted,500);
        println!("Trial {trial}: build_ms={build:.3}, query_ms={query:.3}, sellable={accepted}/1000");
        builds.push(build); queries.push(query);
    }
    builds.sort_by(f64::total_cmp); queries.sort_by(f64::total_cmp);
    println!("Median build_ms={:.3}, median query_ms={:.3}",builds[2],queries[2]);
}
