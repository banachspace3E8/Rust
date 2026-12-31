//Shishir Khanal
//Jan 14, 2025
//Strings in Rust
//Strings is a datatype representing a sequence of characters
//Deref coercion is an implicit type conversion in Rust that automatically converts a reference to a type that implements 
// the Deref trait into a reference to the trait's target type. 
//'+' transfers the ownership to the new string
//Rust includes standard library, a collection of modules built into the core language that assist with developer productivity
use std::io;

fn main() {
    let pirate = "Bloodhook"; //Lives on stack, cannot be changed
    //let empty = String::new(); //empty heap allocated string
    let sailer = String::from(pirate);

    let bad_guy = pirate.to_string(); //Converts ref str to heap allocated string

    println!("{pirate} and {sailer} and {bad_guy}"); //All support display trait

    //Rust doesnt support accessing characters using '[i]'
    //let first_initial = pirate[0]; //&pirate[0] also Will not work
    //Rust looks at the index position of the bytes in memory not the index position of the characters
    //1 englidh character = 1 byte in memory //not true for emoji or other language words
    //Right way is to use byte sequence
    let first_initial = &sailer[0..1];
    let first_initial = &pirate[0..1];
    println!("{first_initial}");

    //Concatenation
    let mut full_name = String::from("Sylvester");
    let last_name = String::from("Stallone");
    full_name.push(' '); //push expects a character
    full_name.push_str(&last_name);//push_str expects a string // Under the hood (Deref coercion): &String -> &str
    println!("{full_name}");
    println!("{last_name}");

    let first_name = String::from("Sylvester");
    let last_name = String::from("Stallone");
    //add method is being invoked upon first_name, &last_name becomes argument to the method
    // let full_name = first_name + &last_name; // Ref to heap string gets converted to ref string
    // println!("{full_name}");
    //println!("{first_name}"); //first name no longer has the ownership so it becomes invalid
    //format! macro
    let icon = format!("{first_name} {last_name}"); //Doesnt transfer ownership //Cleanest way to create a heap allocated string
    println!("{icon}");
    println!("{first_name}");

    //Common string methods
    let mut music_genres = "        Rock, Metal, Country, Rap      ";
    println!("{}", music_genres.trim()); //Remove leading and trailing white spaces
    println!("{}", music_genres.trim_start()); // Remove white spaces at the beginning
    println!("{}", music_genres.trim_end()); // Remove white spaces at the end
    music_genres = music_genres.trim();
    println!("{}", music_genres.to_uppercase()); //Creates a new heap allocated string
    println!("{}", music_genres.to_lowercase()); //Useful when normalizing data
    println!("{}", music_genres.replace("a", "@")); // Replace a with @
    //let genres = music_genres.split(", "); //Returns a split type
    let genres: Vec<&str> = music_genres.split(", ").collect();
    println!("{:?}", genres);

    //User input
    let mut name = String::new();
    println!("What is your name?");
    //io::stdin().read_line(&mut name).expect("Failed to collect input"); // accepts a mutable ref to a heap string, returns Result enum(OK(holds # of bytes collected from user)/Err)
    //println!("Hello, {}", name);
    match io::stdin().read_line(&mut name){
        Ok(_) => println!("Hello, {}", name.trim()),
        Err(message) => println!("There was an error: {message}")
    }
    //Enter press represents a new line break and its being captured //Sam\n
}
