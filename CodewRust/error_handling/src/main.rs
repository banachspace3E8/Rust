//Shishir Khanal
//Jan 23, 2026
//Error handling in Rust - dealing with potential errors from operations that can go wrong
//Recoverable errors -> that we can define a code to handle
//Unrecobverable errors -> that we cannot handle in code, like accessing invalid memory, accessing a non existent index inside a vector etc
//Propagate error -> to send up so that it can be handeled by high level code

use std::{fs, process};
use std::fs::File;
use::std::io::{self, stdin, Read};


fn main() {
    //panic!
    //let a = 1; //This wil lbe cleaned up after rust panicks -> unwinding
    //panic!("Something went wrong");

    // process::exit(0);
    // println!("This wont print!");

    //eprintln!
    println!("Some status update");
    eprintln!("Some error message"); //if i print output to a file, this will not show up in the file, shows up in terminal

    //Open a file
    let file = match File::open("story.txt"){
        Ok(file) => file,
        Err(error) => {
            eprintln!("Error reading the file: {:?}", error);
            process::exit(1);
        }
    };
    println!("{file:#?}");

    //Propagating errors
    let file_result = read_file();
    match file_result{
        Ok(content) => println!("File content: {}", content),
        Err(error) => {
            eprintln!("Error occurred: {:?}", error);
            process::exit(1);
        }
    };
    
    //? operator, read_to_string associated function
    let file_content = read_file();

    //Using ? operator with Option
    let mut animals = vec!["Dog", "Cat", "Elephant"];
    println!("{:?}", length_of_last_element(&mut animals));
    println!("{:?}", length_of_last_element(&mut animals));
    println!("{:?}", length_of_last_element(&mut animals));
    println!("{:?}", length_of_last_element(&mut animals));
    
    
}

fn length_of_last_element(input: &mut Vec<&str>) -> Option<usize>{
    let last_element = input.pop()?;
    Some(last_element.len())
}

//Alternatively, read_to_string function
fn read_file() -> Result<String, io::Error>{
    //Asking user for name
    println!("Please enter the name of the file to open:");
    let mut input = String::new();
    stdin().read_line(&mut input)?;

    //Read to string
    fs::read_to_string(input.trim())
    
}


// //Alternatively, ? operator
// fn read_file() -> Result<String, io::Error>{
//     //Asking user for name
//     println!("Please enter the name of the file to open:");
//     let mut input = String::new();
//     stdin().read_line(&mut input)?;

//     //Read to string
//     let mut file_content = String::new();
//     File::open(input.trim())?.read_to_string(&mut file_content)?;
//     Ok(file_content)
// }

// fn read_file() -> Result<String, io::Error>{
//     //Asking user for name
//     println!("Please enter the name of the file to open:");
//     let mut input = String::new();
//     let user_requested_file = stdin().read_line(&mut input);
    
//     if let Err(error) = user_requested_file {
//         // eprintln!("Error reading input: {:?}", error);
//         // process::exit(1);
//         return Result::Err(error);
//     }

//     let mut file = match File::open(input.trim()) {
//         Ok(file) => file,
//         Err(error) => {
//             // eprintln!("Error opening the file: {:?}", error);
//             // process::exit(1);
//             return Result::Err(error);
//         }
//     };
//     println!("{file:#?}");

//     //Read to string
//     let mut file_content = String::new();
//     let read_operation = file.read_to_string(&mut file_content);

//     if let Err(error) = read_operation {
//         // eprintln!("Error reading the file: {:?}", error);
//         // process::exit(1);
//         return Result::Err(error);
//     }
//     Ok(file_content)
// }
