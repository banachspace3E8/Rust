//Shishir Khanal
//Dec 29, 2026
//Adding and subtracting time in Rust
//100 mil days cant be modeled with NaiveDate
use chrono::{NaiveDate, TimeDelta};
use std::ops::{Add, Sub};

fn main(){
    let birthday = NaiveDate::from_ymd_opt(1991, 4, 12).unwrap();
    println!("{}", birthday.add(TimeDelta::days(5)));

    println!("{}", birthday + TimeDelta::weeks(2) - TimeDelta::days(5));


}