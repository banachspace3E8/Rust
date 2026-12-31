//Shishir Khanal
//Dec 28, 2025
//Control Flow in Rust
//Match statement -> Similar to switch

fn main() {

    let some_condition = true;
    if some_condition{
        println!("This line will be output!");
    }

    if !some_condition {
        println!("This line will NOT be output!");
    }

    let season = "summer";
    if season == "summer" {
        println!("School's out!");
    } else if season == "winter" {
        println!("Brr, so cold!");
    } else if season == "fall"{
        println!("Leaves falling!");
    } else if season == "spring"{
        println!("Lots of rain!");
    }else {
        println!("Not a valid season!");
    }

    even_or_odd(17);

    let evaluation = true;
    
    match evaluation{
        true => {
            println!("The value is true!");
        }
        false => {
            println!("The value is false!");
        }
    } 

    let value = match evaluation{
        true => 20,
        false => 10,
    };

    println!("{value}");
    let season = "spring";
    match season{
        "summer" => println!("School's out!"),
        "winter" => println!("Brr, so cold!"),
        _ => println!("Lots of rain!"),
    }

    let number = 8;
    match number{
        2 | 4 | 6 | 8 => println!("The {number} is even!"),
        1 | 3 | 5 | 7 => println!("The {number} is odd!"),   
        _ => println!("Unknown for now!"),
    }

    match number{
        value if value % 2 == 0 => println!("The {value} is even!"),
        x if x % 2 != 0 => println!("The {value} is odd!"),
        _ => unreachable!(),
    }

    //Iterate
    let mut seconds = 21;
    loop {
        if seconds <= 0{
            println!("Blastoff!");
            break;
        }

        if seconds % 2 == 0{
            println!("{seconds} seconds (even number), skipping 3 secs ..");
            seconds -= 3;
            continue;
        }

        println!("{seconds} seconds to blastoff..");
        seconds -= 1;

    }

    //While loop
    while seconds > 0{

        if seconds % 2 == 0{
            println!("{seconds} seconds (even number), skipping 3 secs ..");
            seconds -= 3;
            continue;
        }

        println!("{seconds} seconds to blastoff..");
        seconds -= 1;

    }
    println!("Blastoff!");

    //Recursion
    countdown(5);

    countdown(5);

    countdown(5);
}


fn even_or_odd(number: i32){
    let result = if number % 2 == 0 {"even"} else {"odd"};
}

fn countdown(seconds: i32){
    if seconds == 0{
        println!("Blastoff!");
        return;
    } else{
        println!("{seconds} seconds to blastoff..");
        countdown(seconds-1);
    }
}