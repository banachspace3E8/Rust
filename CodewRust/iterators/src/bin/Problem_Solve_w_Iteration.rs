//Shishir Khanal
//Dec 25, 2026
//String iteration: Given a sentence, count the number of times each word in a sentence occurs
use std::collections::HashMap;

fn count_characters(text: &str) -> HashMap<char, u32>{
   let words = text.split_whitespace();
   let mut counts = HashMap::new();

   for word in words{
        for character in word.chars(){
            let count = counts.entry(character).or_insert(0);//entry allows up to perform operations depending on whether we have the  key
            *count += 1;
        }
   } 
   counts
}

fn main(){
    println!("{:?}", count_characters("Sally sells sea shells by the sea shore"));

}