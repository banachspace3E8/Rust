//Shishir Khanal
//Dec 29, 2026
//Pointer: vatiable that contains an address in memory
//Reference: Type of pointer that points to valid data
//Rust also supports raw pointers
//Smart pointer: A type that behaves like a pointer, can store additional info/perform more actions

fn main() {
    let mut sushi = String::from("Yellowtail");
    let sushi_ref = &mut sushi;
    //let sushi_ref_2 = &mut sushi; //Rust doesnt allow multiple refs to a mutable var
    //println!("{sushi_ref} and {sushi_ref_2}");

    let sushi_raw_pointer_1 = &raw const sushi; //immutable pointer
    let sushi_raw_pointer_2: *const String = &sushi; //immutable pointer
    let sushi_raw_mutable_pointer_1 = &raw mut sushi;
    let sushi_raw_mutable_pointer_2 = &raw mut sushi;

    drop(sushi);
    unsafe{
        println!("{} {}", *sushi_raw_pointer_1, *sushi_raw_pointer_2);
    }
}
