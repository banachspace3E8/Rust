//Shishir Khanal
//Dec 25, 2026
//String iteration
//chars returns iterator of Unicode characters
//bytes returns an iterator of raw bytes

fn main(){
    let seafood = String::from("Oyster🦪");
    // for byte in seafood.bytes(){
    //     print!("{byte}/");//prints numeric representaion of bytes in memory
    // }

    for character in seafood.chars(){
        print!("{character}/");
    }
    println!("{seafood}");
    println!("{}", seafood.bytes().len());
    println!("{}", seafood.chars().count());
}