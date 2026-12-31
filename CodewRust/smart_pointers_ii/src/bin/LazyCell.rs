//Shishir Khanal
//Dec 31, 2026
//LazyCell : Accepts a closure, defers execution until its used very first time in code
use std::cell::LazyCell;


fn main(){
    let content = "The quick brown fox jumps over a lazy dog";

    let word_count = LazyCell::new(||{
        println!("Counting words");
        content.split_whitespace().count()
    });

    println!("Words: {}", *word_count);
    println!("Words: {}", *word_count);//Also caches data
    println!("Words: {}", *word_count);
}