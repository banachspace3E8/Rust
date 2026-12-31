//Shishir Khanal
//Dec 26, 2026
//take(), rev(), step_by()


fn main(){
    let fifty_numbers = 1..=50;

    //limit iterator to 15 elements, reverse
    for number in fifty_numbers.clone().rev().take(15){
        print!("{number}/");
    }
    println!("");
    //skip first 5 elements
    //Order matters
    for number in fifty_numbers.take(15).skip(5).step_by(2){
        print!("{number}/");
    }
}