//Shishir Khanal
//Feb 3, 2026
//Modules in Rust

use::std::collections::HashMap;
use std::vec;
use::std::fmt::Display;

//These default methods are also a fallback in case the types implementing the trait do not provide their own implementation
pub trait Accomodation{
    fn book(&mut self, name: &str, nights: u32) -> (); //Removing -> () also works
}

pub trait Description{
    fn get_description(&self) -> String{
        String::from("A wonderful place to stay")
    }
}

//Trait bound is when we attach one or more traits to a generic type, constrains on what that generic can be
#[derive(Debug)]
pub struct Hotel<T> {
    name: T,
    reservations: HashMap<String, u32>
}

//If T implements Display Trait then only define new() and summarize()
impl<T: Display> Hotel<T>{
    pub fn summarize(&self) -> String{
        format!("{}: {}", self.name, self.get_description())
    }
}

impl<T> Hotel<T>{
    pub fn new(name: T) -> Self{
        Self { 
            name, 
            reservations: HashMap::new()
         }
    }
}

//Fallback to default method implementation
impl<T> Accomodation for Hotel<T>{
    // fn get_description(&self) -> String{
    //     format!("{} is a pinnacle of luxury", self.name)
    // }

    fn book(&mut self, name: &str, nights: u32) -> (){
        self.reservations.insert(name.to_string(), nights);
    }
}

impl<T> Description for Hotel<T>{}

#[derive(Debug)]
pub struct AirBnB{
    host: String,
    guests: Vec<(String, u32)>
}

impl AirBnB{
    pub fn new(host: &str) -> Self{
        Self { 
            host: host.to_string(), 
            guests: vec![]
        }
    }
}

impl Accomodation for AirBnB{
    fn book(&mut self, name: &str, nights: u32) -> (){
        self.guests.push((name.to_string(), nights));
    }
}

impl Description for AirBnB{
    fn get_description(&self) -> String{
        format!("Please enjoy {}'s apartment", self.host)
    }
}