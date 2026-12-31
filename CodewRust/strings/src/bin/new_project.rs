//Shishir Khanal
//Jan 15, 2025
//Strings Project in Rust

    /*
    Define a `make_money` function that accepts a mutable String reference. The function should concatenate
    the characters "$$$" to the end of the String. Invoke the function in `main`.
     
    Define a `trim_and_capitalize` function that accepts a string slice. It should return a String with
    all whitespace removed and all characters in uppercase. Invoke the function in `main`.
     
    Define an `elements` function that accepts a string slice. It should split the string by all occurrences
    of the `!` symbol and return a vector of the string slices. Invoke the function in `main`.
     
    Example:
    elements("Gold!Silver!Platinum")
    => Vector of ["Gold", "Silver", "Platinum"]
     
    Define a `get_identity` function. The function should ask the user for their first and last name in TWO
    steps (i.e., collect user input twice). Make sure to communicate the instructions to the user.
    For each Result enum you receive, call the `expect` method and provide a custom error message (like
    "Failed to collect first name"). Return a String with the first and last names combined. Invoke
    the `get_identity` function in `main`, and output the returned String.
     
    Example:
    fn main() {
      let name = get_identity();
       println!("{name}"); // Bill Murray
    }
    */
use std::io;

fn make_money(input: &mut String) {
    input.push_str("$$$");
}

fn trim_and_capitalize(slice: &str) -> String{
    slice.replace(" ", "").to_uppercase()
}

fn elements(text: &str) -> Vec<&str> {
    text.split("!").collect::<Vec<&str>>()
}
fn get_identity() -> String{
    let mut first_name = String::new();
    let mut last_name = String::new();
    let input = io::stdin();
    println!("Please enter first name: ");
    input
        .read_line(&mut first_name)
        .expect("Failed to collect first name");
    println!("Please enter Last name: ");
    input
        .read_line(&mut last_name)
        .expect("Failed to collect last name");

    format!("{} {}", first_name.trim(), last_name.trim())
}

fn main(){
  let mut text = String::from("Where is my ");
  make_money(&mut text);
  println!("{text}");

  let txt2 = "Hello Mr, where u at?";
  println!("{}", trim_and_capitalize(txt2));

  let txt3= "Hello!, Hi! where you at?";
  println!("{:?}", elements(txt3));

  let name = get_identity();
  println!("{name}");
}