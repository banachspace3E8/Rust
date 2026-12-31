//Shishir Khanal
//Dec 29, 2026
//Regex: Number of matches
//+ -> 1 or more, () parenthesis allows us to use or logic ;;;;

use regex::Regex;

fn main() {
    //let re = Regex::new(r"\d{3}-\d{3}-\d{4}").unwrap(); // {2} Look for two digits in a row, no overlap // {2,} two or more digits // {2,6} 2,3,4,5,6 digits
    let re = Regex::new(r"\d{3}(\s+|-)\d{3}\s+\d{4}").unwrap();// ...followed by either 1 or more white spaces or a dash 
    //let text = "Hey, this is Shyam. Your program sucks. I can be reached at 555-123-4576 and I'd appreciate a call tomorrow.";
    let text = "Hey, this is Shyam. Your program sucks. I can be reached at 555-123   4576 and I'd appreciate a call tomorrow.";

    for data in re.find_iter(text){
        println!("{:?}", data);
    }
}