//Shishir Khanal
//Dec 24, 2026
//Lifetimes - how long(area/region of a code) a value is valid within the code
//Time during which it exists at a particular memory address
//Lifetime of a reference: reference is a value but it represents a mamory address of another value
//Reference may not outlive the actual data its referencing
//Borrow checker: Part of Rust compiler that validates all borrows(i.e. references) are valid
//Referent: value being borrowed
//reference is the actual borrow
//Non-Lexical Lifetimes - Not lasting until the end of the block

fn main() {
    //Lifetime starts for a
    let a  = 1;
    let dog = String::from("Watson"); // referent: dog
    {
        let b = 2;
        //Lifetime of b ends at the end of nested scope

        let my_pet = &dog;//reference: my_pet
        println!("{my_pet}");
    }
    let c = String::from("Winter");
    //let d = c; //lifetime of c ends when d becomes the owner of string
    drop(c);
    println!("{dog}");
    




    //Lifetime ends for a
}
