//Shishir Khanal
//Dec 26, 2026
//sort(), sort_by()

#[derive(Debug)]
struct GasStation{
    snack_count: u32,
    manager: String,
    employee_count: u32
}

fn main(){
    let mut points = [3, 8, 2, 1, 5];
    println!("{}", points.is_sorted());
    //ascending sort
    points.sort();

    println!("{points:?}");
    println!("{}", points.is_sorted());

    points.reverse();

    println!("{points:?}");
    println!("{}", points.is_sorted());

    let mut exercises = ["Squat", "bench", "deadlift"];
    exercises.sort();
    println!("{exercises:?}");//alphabetical order, Capital > lowercase

    let mobil = GasStation{
        snack_count: 100,
        manager: String::from("Meg Mobil"),
        employee_count: 3
    };

    let exxon = GasStation{
        snack_count: 130,
        manager: String::from("Eric Exxon"),
        employee_count: 4
    };

    let shell = GasStation{
        snack_count: 50,
        manager: String::from("Shane Shell"),
        employee_count: 2
    };

    let mut stops = [mobil, exxon, shell];
    stops.sort_by_key(|station|{station.snack_count});
    println!("{stops:?}");
    //Descending sort
    stops.sort_by_key(|station|{-(station.employee_count as i32) });
    println!("{stops:?}");
}