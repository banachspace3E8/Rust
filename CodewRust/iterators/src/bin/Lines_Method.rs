//Shishir Khanal
//Dec 26, 2026
//lines(): returns an iterator of string's individual lines
use std::fs;
use std::path::Path;
use std::io;

//Return OK variant
fn main() -> io::Result<()>{
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("story.txt");
    let contents = fs::read_to_string(path)?;//try operator

    for line in contents.lines(){
        println!("{line}");
    }

    Ok(())
}