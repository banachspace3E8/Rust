//Shishir Khanal
//Dec 29, 2026
//Anchors

use regex::Regex;

fn main() {
    //let re = Regex::new(r"\d+$").unwrap(); //one or more digits in seq at the end of text
    let re = Regex::new(r"^/v\d+").unwrap();//beginning of string look for /v and one or more digit 
    //let text = "/users/1/posts/353";
    let text = "/v3/items/v2/prices/v9";

    for data in re.find_iter(text){
        println!("{:?}", data);
    }
}