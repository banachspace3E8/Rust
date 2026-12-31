//Shishir Khanal
//Dec 29, 2026
//Capture Groups: isolates a segment of the pattern use parenthesis
//(.+) -> Greedy: One or more characters
//(.+?) -> Non greedy: One or more characters until you get to the next pattern match

//replace_all: swaps all occurences of the regex search pattern within the haystack

use regex::Regex;

fn main() {

    let re = Regex::new(r"(?<street_number>\d+)(.+?)(?<state>\w{2})\s\w+").unwrap();//one or more digits and one or more any chars, until you reach to 2 word chars
    let text = "123 Elm Street, Palm Springs, CA";
    let captures = re.captures(text).unwrap();

    println!("{}", &captures["street_number"]);
    println!("{}", &captures["state"]);
    // println!("{}", &captures[0]); //Matched by parenthesis pattern on left
    // println!("{}", &captures[2]); //matched by capture group on middle
    // println!("{}", &captures[3]);

    let re = Regex::new(r"(?<count>\d+)\s(?<fruit>\w+)").unwrap(); // one or more digits, swap <number> with <number> delicious
    let text = "I have 2 apples and 10 bananas";
    let result = re.replace_all(text, "$fruit ($count)");
    println!("{result}");
}