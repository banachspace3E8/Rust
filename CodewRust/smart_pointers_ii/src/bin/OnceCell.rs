//Shishir Khanal
//Dec 31, 2026
//Run once and then cache is for reuse
use std::cell::OnceCell;

struct TextDocument {
    content: String,
    cached_word_count: OnceCell<usize>
}

impl TextDocument{
    fn new(content: &str) -> Self {
        Self {
            content: content.to_string(),
            cached_word_count: OnceCell::new()
        }
    }

    fn word_count(&self) -> usize{
        *self.cached_word_count.get_or_init(||{
            println!("Counting words ..");
            self.content.split_whitespace().count()
        })

    }
}

fn main(){
    //let cell: OnceCell<String> = OnceCell::new();

    // println!("{:?}", cell.get()); //returns Option enum

    // cell.set(String::from("My DB connection")).unwrap();

    // println!("{:?}", cell.get());

    // let result = cell.set(String::from("World")); //Second attempt to set a value, fails
    // println!("{:?}", result);

    // println!("{:?}", cell.get());

    // let value = cell.get_or_init(|| {
    //                         println!("Computing an expensive");
    //                         String::from("Expensive Computation")
    //                     }); //run once and cache 
    // println!("{value}");

    // let value = cell.get_or_init(|| {
    //                         println!("Computing again");
    //                         String::from("Another Expensive Computation")
    //                     }); //doesnt run this line
    // println!("{value}");

    let doc = TextDocument::new("The quick brown fox jumped over a lazy dog");
    println!("Words {}", doc.word_count());
    println!("Words {}", doc.word_count()); //The code uses cached value for subsequent runs
    println!("Words {}", doc.word_count());
    println!("Words {}", doc.word_count());
}

