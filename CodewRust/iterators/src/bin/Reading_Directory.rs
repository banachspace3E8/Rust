//Shishir Khanal
//Dec 26, 2026
//fs::read_dir() returns io::Result<ReadDir> enum
//ReadDir struct implements the Iterator trait
//DirEntry struct supports a 'path' method
//fs::read_to_string function returns a io::Result<String>

use std::fs;
//use std::process;
use std::io;

fn main() -> io::Result<()>{
    //In case of error, ? will terminate program early and propagate error upwards
    for entry_result in fs::read_dir("./")? {
        //Only execute the block if the 'if' condition is met
        if let Ok(entry) = entry_result{
            let entryname = entry.path();
            let metadata = fs::metadata(&entryname)?;
            if metadata.is_file(){
                println!("{entryname:?}\n--------------");
                let contents = fs::read_to_string(&entryname)?;
                println!("{contents}")
            }
        }
        
        // match entry_result{
        //     Ok(entry) => println!("{:?}", entry.path()),
        //     Err(error) => eprintln!("Could not read entry: {error}")
        // }
    }
    Ok(())
    
    // let directory = fs::read_dir("./").unwrap_or_else(|error|{
    //     eprintln!("Couldnot read directory: {error}");
    //     process::exit(1);
    // });

    // for entry_result in directory{
    //     match entry_result{
    //         Ok(entry) => println!("{:?}", entry.path()),
    //         Err(error) => eprintln!("Could not read entry: {error}")
    //     }
    // }
}