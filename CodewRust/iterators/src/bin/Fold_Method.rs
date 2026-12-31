//Shishir Khanal
//Dec 26, 2026
//fold(): Exhausts the iterator to build up and produce a single value at the end of the iteration
//fold(starting_value, |accumulator, current_element| {})
use std::collections::HashMap;

struct SupportStaff{
    day: String,
    employee: String
}

fn main(){
    let earnings = [4, 7, 19, 20];
    let sum = earnings.into_iter().fold(0, |total, current| { 
        println!("Total: {total} Current: {current}");
        total + current 
    });
    println!("{sum}");

    let week = [
        SupportStaff{
            day: String::from("Monday"),
            employee: String::from("Brian")
        },
        SupportStaff{
            day: String::from("Tuesday"),
            employee: String::from("Cam")
        },
        SupportStaff{
            day: String::from("Wednesday"),
            employee: String::from("Hary")
        }
    ];
    let map = week.into_iter()
                                        .fold(HashMap::new(), |mut data, entry|{
                                            data.insert(entry.day, entry.employee);
                                            data
                                        });
    println!("{map:?}");
}