//Shishir Khanal
//Dec 30, 2026
//Deref and Deref mut trait
//Deref gets us immutable ref
//Deref mut (subtrait of Deref) gets us mutable reference to the data being stored

use std::ops::{Deref, DerefMut};

struct CustomBox<T, U>{
    data: T,
    more_data: U

}


impl<T, U> CustomBox<T, U> {
    fn new(data: T, more_data: U) -> Self {
        Self { data, more_data }
    }
}

impl<T, U> Deref for CustomBox<T, U>{
    type Target = U;

    fn deref(&self) -> &Self::Target { //&T
        &self.more_data
    }
}

impl<T, U> DerefMut for CustomBox<T, U>{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.more_data
    }
}

impl<T, U> Drop for CustomBox<T, U> {
    fn drop(&mut self){
        println!("Cleaning up related files on Hard drive");
        println!("Terminating network connection");
        println!("Removing CustomBox from memory");
    }
}

fn main(){
    let mut boxy = Box::new(3.14);
    *boxy = 6.28;
    println!("{}", *boxy);

    let mut custom_boxy = CustomBox::new(3.15, "Hello");
    *custom_boxy = "Hi"; 
    println!("{}", *custom_boxy);
    //println!("{}", *(custom_boxy.deref())); //behind the scenes
}