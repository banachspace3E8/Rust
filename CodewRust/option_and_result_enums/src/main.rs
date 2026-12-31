//Shishir Khanal
//Jan 9, 2025
//Option and Result enums in Rust
//Option -> Models where a type could be a valid value or nothing at all (Presence/Absence)
//        Option::None -> Absent Value      Option::Some(T) -> represents a present value
// unwrap() -> attempts to extract the associated data out of the 'Some' variant -> assumes you always have something to extract
// expect() -> similar to unwrap but allows to customize the error message //both are optimistic
// Rust Prelude -> collection of named constructs that are available automatically in every program (eg, types ,functions, macros, Option(including Some/None))
//Result Enum -> Model Success/Error -> Ok/Err(similar to exception) // Rust doesnt have'exceptions' patterns
//enum Result<T, E>, the concrete types T and E may/maynot implement copy trait, if not ownership will move to the variable its being assigned to
//if-let --> Compare dynamic value with hard coded enum variant (Combines: if with variable declaration)

fn main() {
    let a = Option::Some(5);
    let b = Option::Some("hello");
    let c = Option::Some(true);

    let a: Option<i8> = Option::Some(5);
    //Turbofish Operator
    let a = Option::<i16>::Some(5);

    let d: Option<&str> = Option::None;
    //get method on array uses option enum
    let musical_instruments = [
        String::from("Guitar"),
        String::from("Drums"),
        String::from("Bass")
    ];

    //Get method gives you a reference
    let bass = musical_instruments.get(2);
    println!("{:?}", bass); // Rust implements copy trait on Option enum
    let valid_instrument = bass.unwrap();
    println!("{valid_instrument}"); // Works
    //Runtime Error
    let invalid_instrument = musical_instruments.get(100);
    println!("{:?}", invalid_instrument);
    //invalid_instrument.unwrap(); // Runtime error // No asociated data, nothing to unwrap
    //invalid_instrument.expect("Unable to retrive musical instrument");

    //match with Option
    // match bass {
    //     Option::Some(instrument) => println!("Playing the {instrument}"),
    //     Option::None => println!("Singing with my voice")
    // }
    // match invalid_instrument {
    //     Option::Some(invalid_instrument) => println!("Playing the {invalid_instrument}"),
    //     Option::None => println!("Singing with my voice")
    // }
    play(bass);
    play(invalid_instrument);

    //Return Option enum
    let availability = is_item_in_stock(false, false);
    println!("{availability:?}");

    match availability {
        // Option::Some(true) => println!("Yes, Item is available"),
        // Option::Some(false) => println!("No, Item is not available"),
        // Option::None => println!("Your item doesn't exist in our system")
        Some(true) => println!("Yes, Item is available"),
        Some(false) => println!("No, Item is not available"),
        None => println!("Your item doesn't exist in our system")
    }

    //unwrap_or
    let present_value = Some(13);
    let missing_value = None;

    //Give back 0 if the value is 'Option::None'
    println!("{}", present_value.unwrap_or(0));
    println!("{}", missing_value.unwrap_or(100)); //Fallback value must be of same data type as missing_value

    //Option from Scratch
    let some_option = MyOption::Some(100);
    println!("{}", some_option.unwrap());
    println!("{}", some_option.unwrap_or(13));

    let none_option = MyOption::None;
    println!("{}", none_option.unwrap_or(13));

    //Result Enum
    //Result<T, E>
    //let ok: Result<i8, &str> = Result::Ok(5);
    let ok: Result<i8, &str> = Ok(5);
    println!("{ok:?}");
    let disaster: Result<i8, &str> = Result::Err("Something went wrong");
    println!("{disaster:?}");

    let text = "50";
    let text_as_number = text.parse::<i32>();
    println!("{:?}", text_as_number);

    let text = "Alabama";
    let text_as_number = text.parse::<i32>();
    println!("{:?}", text_as_number);

    //Return Result Enum from function
    let result: Result<f64, String> = divide(10.0, 0.0);
    // match result {
    //     Ok(calculation) => println!("Result: {}", calculation),
    //     Err(message) => println!("Error: {}", message)
    // }
    //println!("{}", result.unwrap());
    //println!("{}", result.expect("Unable to parse calculation"));
    //println!("{}", result.unwrap_or(0.0));
    println!("{}", result.is_ok());
    println!("{}", result.is_err());

    //Ownership issues with the Result
    let my_result = operation(true);
    let content = match my_result{
        Ok(message) => message,
        Err(error) => error
    };
    println!("{}", my_result.unwrap());

    //While let Construct
    let mut sauces = vec!["Mayonaise", "Ketchup", "Ranch"];

    while let Some(sauce) = sauces.pop() {
        println!("The next sauce is {sauce}");
    }
}

fn play(instrument_option: Option<&String>){
    match instrument_option{
        Option::Some(invalid_instrument) => println!("Playing the {invalid_instrument}"),
        Option::None => println!("Singing with my voice")
    }
}

//Return Option enum, Needs to be complemented with concrete type
//Have to keep while defining return type, prefix you can remove Option
fn is_item_in_stock(item_is_in_system: bool, item_is_in_stock: bool) -> Option<bool> {
    if item_is_in_system && item_is_in_stock {
        //Option::Some(true)
        Some(true)
    } else if item_is_in_system {
        Some(false)
    } else{
        None
    }
}

//Option from Scratch
#[derive(Debug, Copy, Clone)]
enum MyOption {
    Some(i32),
    None
}

impl MyOption{
    fn unwrap(self) -> i32 {
        match self {
            MyOption::Some(value) => value,
            MyOption::None => panic!("Uh Oh"),
        }
    }

    fn unwrap_or(self, fallback_value: i32) -> i32 {
        match self {
            MyOption::Some(value) => value,
            MyOption::None => fallback_value
        }
    }
}

//Return Result Enum from function
fn divide(numerator: f64, denominator: f64) -> Result<f64, String>{
    if denominator == 0.0{
        Err("Cannot divide by zero".to_string())
    }else{
        Ok(numerator/denominator)
    }
}

//Ownership issues with Result enum
// fn operation(great_success: bool) -> Result<String, String>{
//     if great_success{
//         Ok("Success".to_string())
//     }else {
//         Err("Error".to_string())
//     }
// }

fn operation(great_success: bool) -> Result<&'static str, &'static str>{
    if great_success{
        Ok("Success")
    }else {
        Err("Error")
    }
}