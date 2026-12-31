//Shishir Khanal
//Feb 3, 2026
//Traits Scope in Rust
//Traits can manage data methods on a type and associated functions
//Associated functions live on the type itself not on instances of the type
use std::ops::Add;
use std::str::FromStr;

fn main(){
    let a = 5;
    let b = 10;
    let sum = a.add(b); //Using Add trait from std::ops
    println!("{sum}");

    let numeric_count = u64::from_str("5");
    println!("{}", numeric_count.unwrap());
}