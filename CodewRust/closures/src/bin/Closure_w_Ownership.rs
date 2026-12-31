//Shishir Khanal
//Dec 24, 2026
//Closures with ownership
//Move keyword

fn main(){
    let number = 13;
    //Closure will copy the value for future use
    let capture_number = || number;
    capture_number();
    let a = capture_number();
    let b = capture_number();
    println!("{a} {b} {number}");

    let first_name = String::from("Alice");
    let capture_string = || {
        let person = first_name;
        println!("{person}");
    };
    //Ownership move happens at declaration of closure
    //println!("{first_name}");
    capture_string();
    //Cant invoke the function multiple times
    //movement of ownership is one time step
    //capture_string();

    let first_name2 = String::from("Alice");
    let last_name = String::from("Wonder");
    //ownership moved but not consumed
    let capture_string2 = move || {
        println!("{first_name2} {last_name}");
    };
    capture_string2();
    capture_string2();
    capture_string2();
    //println!("{first_name2} {last_name}");
}