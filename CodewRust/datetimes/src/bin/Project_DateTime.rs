//Shishir Khanal
//Dec 29, 2026
//Datetime project

/*
Our program has received a vector of events from an event tracking software. Each event is modeled as a
tuple containing a datetime stamp and the event description. Unfortunately, some of the data was
corrupted in transit. Thus, some events are modeled with a tuple of two "ERR" values.
 
Your goal is to:
- Filter out the valid events from the vector
 
- Create a DateTime struct from each valid event by parsing the correct data from each datetime string
 
- Iterate over the events. Print out each event time with the year, month, day, hour, minutes, and
  seconds. The time should be printed in UTC time
 
- For any event after the first, print out the time gap between the current event and the previous one
 
This should be the final output of your program when it runs:
 
Event time: 2025-04-19 20:00:00
Event message: Started Rust study session
 
Event time: 2025-04-20 12:05:30
Event message: Made breakfast
Time since previous event: 16h 5m 30s
 
Event time: 2025-04-23 02:10:45
Event message: Went to bed
Time since previous event: 62h 5m 15s
 
Event time: 2025-04-25 13:00:03
Event message: Resumed Rust study
Time since previous event: 58h 49m 18s
*/
use chrono::prelude::*;

fn main(){
    let erroneus_data: Vec<(&str, &str)> = vec![
                                                ("2025-04-19 20:00:00 -04:00", "Started Rust study session"),
                                                ("2025-04-20 12:05:30 -04:00", "Made breakfast"),
                                                ("ERR", "ERR"),
                                                ("2025-04-23 02:10:45 -04:00", "Went to bed"),
                                                ("2025-04-25 13:00:03 -04:00", "Resumed Rust study"),
                                                ("ERR", "ERR")
                                            ];


    let filtered_data = erroneus_data
                        .into_iter()
                        .filter_map(|(raw_time, label)| {
                            let naive = DateTime::parse_from_str(raw_time, "%Y-%m-%d %H:%M:%S %z").ok()?;
                            Some((naive.with_timezone(&Utc), label))
                        })
                        .collect::<Vec<(DateTime<Utc>, &str)>>();
    //println!("{:#?}", filtered_data);

    let mut last_time: Option<DateTime<Utc>> = None;
    for (utc_datetime, label) in filtered_data.into_iter(){
        let display_time = utc_datetime.format("%Y-%m-%d %H:%M:%S");
        println!("Event time: {}", display_time);
        println!("Event message: {}", label);
        
        if let Some(last_time) = last_time {
            let difference = utc_datetime - last_time;
            let hours = difference.num_hours();
            let mins = difference.num_minutes() % 60;
            let secs = difference.num_seconds() % 60;

            println!("Time since previous event: {}h {}m {}s", hours, mins, secs);
        }
        println!();
        last_time = Some(utc_datetime);
    }
}