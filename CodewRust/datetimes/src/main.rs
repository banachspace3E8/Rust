//Shishir Khanal
//Dec 29, 2026
//Datetimes in Rust

use chrono::{NaiveDate, TimeDelta};


fn main() {
    let birthday = NaiveDate::from_ymd_opt(1991, 4, 12);
    println!("{birthday:?}");
    let birthday = birthday.unwrap();
    println!("{birthday:?}");
    let bday = "1991-04-12";
    let bday = bday.parse::<NaiveDate>().expect("Unable to parse NaiveDate from string");
    println!("{bday:?}");

    let five_seconds = TimeDelta::new(5, 0);
    println!("{five_seconds:?}");

    let invalid = TimeDelta::new(5, 1_000_000_000);
    println!("{invalid:?}");  

    let neg_five_seconds = TimeDelta::new(-5, 0);
    println!("{neg_five_seconds:?}");   

    //Inernally uses states of seconds and ns
    let five_mins = TimeDelta::minutes(5);
    println!("{five_mins:?}"); 

    let five_hours = TimeDelta::hours(5);
    println!("{five_hours:?}"); 

    let five_weeks = TimeDelta::weeks(5);
    println!("{five_weeks:?}"); 

    let five_days = TimeDelta::days(5);
    println!("{five_days:?}");

    println!("{:?}",five_weeks.num_days()); 
    println!("{:?}",five_weeks.num_hours()); 
    println!("{:?}",five_weeks.num_minutes()); 
    println!("{:?}",five_weeks.num_seconds());  

    let total_duration = five_weeks + five_days + five_hours + five_mins;
    println!("{} weeks, {} days, {} hours, {} mins", total_duration.num_weeks(), total_duration.num_days(), total_duration.num_hours(), total_duration.num_minutes());
}
