//Shishir Khanal
//Dec 29, 2026
//Converting Time zones
use chrono::prelude::*;
use chrono_tz::America::Los_Angeles;

fn main(){
    let local_time = Local::now();
    let la_time = local_time.with_timezone(&Los_Angeles);
    println!("{}", local_time);
    println!("{}", la_time);
}