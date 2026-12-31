//Shishir Khanal
//Nov 7, 2026
//Display Trait on a Struct
//Custom implementation and derive debug macro simulataneous implementation will cause a conflict
//Drop Trait: Implemented by heap -> deallocate memory -> cleanup operations
use std::fmt::{Debug, Display, Formatter, Result};
use std::fs;
use std::ops::Drop;
use std::path::Path;

//#[derive(Debug)]
enum AppleType{
    RedDelicious,
    GrannySmith,
}

impl Display for AppleType{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result{
        match self{
            AppleType::RedDelicious => write!(formatter, "🍎 Delicious 🍎"),
            AppleType::GrannySmith => write!(formatter, "🍏 Granny Smith 🍏"),
        }
    }
}

impl Debug for AppleType{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result{
        match self{
            AppleType::RedDelicious => write!(formatter, "AppleType::RedDilicious"),
            AppleType::GrannySmith => write!(formatter, "AppleType::GrannySmith"),
        }
    }
}

//#[derive(Debug)]
struct Apple{
    kind: AppleType,
    price: f64
}

impl Display for Apple{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result{
        write!(formatter, "{} for {}", self.kind, self.price)
    }
}

impl Debug for Apple{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result{
        // write!(formatter, 
        //     "Apple :: | Kind: {:?}, Price: {} ]",
        //     self.kind, self.price)
        //Alternative way to implement Debug trait
        formatter.debug_struct("** Apple **")
            .field("Kind", &self.kind)
            .field("Price", &self.price)
            .finish()   
    }
}

impl Drop for Apple{
    fn drop(&mut self){
        println!("Apple is being cleaned up");
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apple.txt");
        match fs::remove_file(path){
            Ok(_) => println!("Goodbye, my sweet apple"),
            Err(error) => eprintln!("Error deleting file: {error}")
         }
    }
}

fn main(){
    let lunch_snack: Apple = Apple { kind: AppleType::GrannySmith, price: 1.04 };
    println!("{}", lunch_snack); //Call display Trait

    let dinner_snack: Apple = Apple { kind: AppleType::RedDelicious, price: 1.15 };
    println!("{:?}", dinner_snack);//Call debug trait
}

