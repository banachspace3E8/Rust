//Shishir Khanal
//Dec 30, 2026
//Trait Objects: Handling Multiple Errors
//Dyanamic Dispatch : At runtime, the program will determine the exact type and invoke the appropriate method on it
use std::fs;
use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
struct NumberIsUnImpressiveError;

impl Display for NumberIsUnImpressiveError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "That number is just too small")
    }
}

impl Error for NumberIsUnImpressiveError {}

fn read_number_from_file(path: &str) -> Result<i32, Box<dyn Error>> {
    //let file_contents  = fs::read_to_string(path)?;//? will automatically handle creation of box
    //under the hood
    let file_contents = match fs::read_to_string(path){
        Ok(content) => content,
        Err(error) => return Err(Box::new(error))
    };

    //let parsed_number = file_contents.parse::<i32>()?;//Error return type is ParseIntError
    let number = match file_contents.parse::<i32>() {
                        Ok(number) => number,
                        Err(error) => return Err(Box::new(error)),
                    };
    
    //Ok(parsed_number)
    if number < 100{
        Err(Box::new(NumberIsUnImpressiveError))
    }else{
        Ok(number)
    }
}

fn main(){
    // match "5".parse::<i32>(){
    //     Ok(number) => println!("{number}"),
    //     Err(error) => println!("My parseINtError: {error:?}")
    // }
    match read_number_from_file("value.txt") { //"nonsense.txt" -> File doesnt exist: Throws IO error
        Ok(value) => println!("The number is {value}"),
        Err(error) => println!("The error {error}")
    }

}