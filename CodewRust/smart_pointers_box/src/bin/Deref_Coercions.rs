//Shishir Khanal
//Dec 30, 2026
//When given a ref to a type that implements the Deref trait,
//Rust will convert it into a ref of another type if necessary

use std::ops::Deref;

fn main(){
    let text = String::from("Hello");
    //let the_slice = text.deref();
    //output_text(the_slice); //&String -> &str
    let my_box = Box::new(text);
    //let value = &(*my_box)[..]; //Manually without using deref coercion
    output_text(&my_box); //&Box -> &String -> &str
}

fn output_text(text: &str) {
    println!("{}", text);
}