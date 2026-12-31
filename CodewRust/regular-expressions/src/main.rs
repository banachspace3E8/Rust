//Shishir Khanal
//Dec 29, 2026
//Regex: search pattern for a text
//raw string r"\n" -> gets treated as raw string and not escape characters
//\b word boundary : gap between alphanumeric, whitespace or punctuation , groups special chars and whitespace together
//'.' is a meta character, any character, whatsoever
use regex::Regex;


fn main() {
    //let re = Regex::new(r"ue").unwrap();
    //let re = Regex::new(r"\d").unwrap(); //match any numeric digits
    //let re = Regex::new(r"\D").unwrap(); //match any non numeric digits General ROT: Capital digit mean inversely to lower case digits
    //let re = Regex::new(r"\w").unwrap(); //match any alphanumeric chars(excludes spaces and special chars) , Inverse: \W -> not alphanumeric
    //let re = Regex::new(r"\s").unwrap(); //Whitespaces, Inverse: \S -> anything thats not a whitespace
    //let re = Regex::new(r"\bc").unwrap(); //Look for a word boundary and grab the word starting with char 'c'
    //let re = Regex::new(r"e\b").unwrap(); //Look for word ending with 'e'
    //let re = Regex::new(r"i.").unwrap(); // starting with i and whatsoever char next
    //let re = Regex::new(r"\.").unwrap(); // fullstop char
    //let re = Regex::new(r"h.").unwrap(); // h followed by fill stop
    //let re = Regex::new(r"[vri]").unwrap(); // looks for chars 'v', 'r', 'i';;; \b[vri] -> word boundary + 'v'/'r'/'i'
    let re = Regex::new(r"\b[A-La-l]\b").unwrap(); // chars between (A and L) or (a and l)
 
    //let text = "my movie 🍿 queue";
    let text = "My zip code is 90210. I am very rich.";

    //Deal with multiple matches
    for data in re.find_iter(text){
        //println!("{}  {}  {}", data.start(), data.end(), data.as_str());
        println!("{:?}", data);
    }

    // match re.find(text){
    //     Some(data) => {println!("{}  {}  {}", data.start(), data.end(), data.as_str());}
    //     None => {println!("No match was found");}
    // }
    //Match { start: 10, end: 12, string: "ue" } //byte positions
}

