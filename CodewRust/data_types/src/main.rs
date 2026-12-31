
//Scalar types: integers, floating-point numbers, Booleans, and characters.
//Signed: Support positive and negative values
//Unsigned: Support only non-negative values and 0
// i32 -> iinteger 32 bits memory required
//8 bits = 1 byte
fn main() {
    //Integers
    let eight_bit: i8 = -112;
    let eight_bit_unsigned: i8 = -15;

    let sixteen_bit_signed: i16 = -32500;
    let sixteen_bit_unsigned: u16 = 65000;

    let thirty_two_bit_signed: i32 = -2147483648;
    let thirty_two_bit_unsigned: u32 = 4294967295;

    let some_value = 20i8;

    let sixteen_bit_signed = 6_1_3_2_500;

    //usize
    //isize
    //On a 32bit computer, this will be i32
    //On a 64bit computer, this will be i64
    let days: usize = 55;
    let years: isize = -15_000;

    //String
    //String literals-> Hardcoded strings like print Hello World
    println!("Dear Emilty,\nHow have you been ?");
    println!("\tOnce upon a time...");
    println!("Juliet said \"O Romeo, Romeo! wherefore art thou Romeo?\"");

    let filepath: &str = "C:\\Users\\Alice\\Documents\\file.txt";
    println!("{filepath}");

    //Methods
    let value: i32 = -15;
    println!("{}", value.abs());

    let empty_space: &str = "   Hello, World!   ";
    println!("'{}'", empty_space.trim());

    //Floating point types
    let pi: f64 = 3.1415926535897932384;
    println!("Value of pi is {:.3}", pi);

    //Casting
    let miles_away = 50;
    let miles_away_i8 = miles_away as i8;

    let miles_away = 100.329032;
    let miles_away = miles_away as f32;
    let miles_away_int = miles_away as i32;
    println!("Miles away: {miles_away_int}");

    //Math Operations
    let sum = 5 + 10;
    let difference = 10 - 6;
    let multiplication = 3 * 7;
    let floor_division = 56 / 8;
    println!("{floor_division}");
    let decimal_division = 5.0 / 3.0;
    println!("{decimal_division}");

    let remainder = 43 % 5;
    println!("{remainder}");

    //Augmented Assignment operator
    let mut year = 2025;
    year += 1;
    println!("New year is {year}");

    year -= 5;
    println!("New year is {year}");

    year *= 2;
    println!("New year is {year}");

    year /= 4;
    println!("New year is {year}");

    //Booleanprintln!("{apples:?}");
    let is_handsome = true;
    let is_silly = !false;
    println!("Handsome: {is_handsome}. Silly: {is_silly}");

    let age: i32 = 21;
    let is_young = age < 35;
    println!("{is_young}");

    //Equality/Inequality Operators
    println!("{}", "Coke" == "Pepsi");
    println!("{}", "Coke" != "Pepsi");
    println!("{}", "Coke" == "coke");
    println!("{}", "Coke" == "Coke ");
    println!("{}", "Coke" == "Coke");
    println!("{}", 13 == 13.0 as i32);

    //AND
    let purchased_ticket = true;
    let plane_on_time = true;
    let employee = ("Molly", 32, "Marketting");
    // Short circuit evaluation: Evaluate first condition and if false, skip evaluating second condition
    let making_event = purchased_ticket && plane_on_time;
    let is_silly = !false;
    println!("Handsome: {is_handsome}. Silly: {is_silly}");

    let age: i32 = 21;
    let is_young = age < 35;
    println!("{is_young}");

    //Equality/Inequality Operators
    println!("{}", "Coke" == "Pepsi");
    println!("{}", "Coke" != "Pepsi");
    println!("It is {} that I will make it to the event.", making_event);

    //OR
    let user_has_paid_for_subscription = false;
    let user_is_admin = true;
    let user_can_see_premium_experience = user_has_paid_for_subscription || user_is_admin;
    println!("Can user see my site? {}", user_can_see_premium_experience);

    //Character type
    let first_initial = 'B';
    let emoji = '😄';

    println!(
        "{} {}",
        first_initial.is_alphabetic(),
        emoji.is_alphabetic()
    );

    println!("{} {}", first_initial.is_uppercase(), emoji.is_uppercase());
    println!("{} {}", first_initial.is_lowercase(), emoji.is_lowercase());

    //Array
    let numbers = [4, 8, 15, 16, 23, 42];
    let apples = ["Red Delicious", "Granny Smith", "Fuji", "Gala"];
    println!("Length {}", apples.len());
    let currency_rates: [f64; 0] = [];

    let first = apples[0];
    let second = apples[1];
    println!("First apple: {}, Second apple: {}", first, second);

    //Traits -> A contract that requires a type support one or more methods
    //Display Trait -> Compiler invokes format method under the hood (meant for user)
    println!("{}", 5);
    println!("{}", 3.14);
    println!("{}", true);
    //println!("{}", apples);

    //Debug trait -> format the output in a programmer-facing, debugging context
    println!("{apples:?}");
    println!("{apples:#?}");

    //dbg macro -> returns a value of a given expression for quick and dirty debugging
    dbg!(2+2);
    dbg!(apples);

    //Tuple Type
    let employee = ("Molly", 32, "Marketting");
    //let name = employee.0;
    //let age = employee.1;
    //let department = employee.2;

    let (name, age, department) = employee;

    println!("Name: {}, Age: {}, Department: {}", name, age, department);

    println!("{employee:?}");

    //Range Iteration -> sequence of continuous values
    let month_days = 1..31;
    println!("{month_days:?}");

    let month_days = 1..=31;
    println!("{month_days:?}");

    for number in month_days{
        println!("{}", number);
    }

    let letters = 'b'..'f';

    for letter in letters {
        println!("{}", letter);
    }

    let colors = ["Red", "Green", "Blue"];

    for color in colors {
        println!("{}", color);
    }

    //Generics -> is a type argument. 
    let month_days: std::ops::Range<i32> = 1..31;
    let letters: std::ops::Range<char> = 'b'..'f';



}