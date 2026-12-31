//Shishir Khanal
//Dec 30, 2025
//Reference and Borrowing in Rust
// meal: String -> Take full ownership of string and do not have permission to modify
// mut meal: String -> Full ownership + permission to modify
//meal: &String -> meal is a ref to a string, doesnt have permission to update the value at that memory address
//meal: &mut String -> Mutable reference to string, we can get to the address and update however we like
//References allow accessing and acting on a piece of data without duplicating
//Rust allows any number of immutable references as you want
fn main() {
    let mut current_meal = String::new();
    add_flour(&mut current_meal);
    show_my_meal(&current_meal);

    let car = String::from("Red");
    let ref1 = &car;
    let ref2 = &car;
    println!("{ref1} and {ref2} and {}", &car);

    //Mutable reference Restrictions
    //A value can only have a single mutable reference at a time
    let mut car = String::from("Red");
    let ref1 = &mut car;
    //let ref2 = &car; // Immutable borrow
    //println!("{ref1} and {ref2} and {}", &car); // Multiple references to mutable values not allowed
    let ref2 = &car; 
    println!("{ref2}");

    //Ownership with immutable and mutable References
    let coffee = String::from("Mocha");
    let a = &coffee;
    let b = a;
    println!("{a} and {b}");

    let mut coffee = String::from("Mocha");
    let a = &mut coffee;
    //Mutable ref doesnt implement the copy trait, ownership start to apply
    let b = a;
    //println!("{a} and {b}"); // This will error
    //var a is the owner of mutable ref -> Ownership moves to b this invalidates variable a
    println!("{b}"); 


    //Dangling References -> pointer to a memory address that has been deallocated
    //Rust validates that any reference to data cannot be used after the data that it references has been deallocated
    //Cant have a reference outlive the data
    //let reference = create_city();
    let city = create_city();
    println!("{city}");

    //Ownerships with arrays and Tuples
    let registrations = [true, false, true];
    let first = registrations[0];
    println!("{first} and {registrations:?}");

    //String type doesnt implement to a copy trait
    let languages = [String::from("Rust"), String::from("Javascript")];
    //let first = languages[0].clone();
    let first = &languages[0];
    println!("{first} and {languages:?}");
    
    //for tuples
    let registrations = (true, false, true);
    let first = registrations.0;
    println!("{first} and {registrations:?}");

    //String type doesnt implement to a copy trait
    let languages = (String::from("Rust"), String::from("Javascript"));
    //let first = languages[0].clone();
    let first = &languages.0;
    println!("{first} and {languages:?}");
}

fn add_flour(meal: &mut String){
    meal.push_str("Add flour");
}

//meal will be the owner of address but wont be the owner of the string
//meal wont have write access
fn show_my_meal(meal: &String){
    println!("Meal steps: {meal}");
}

fn create_city() -> String{
    //city ref deallocated after the function executes so cant pass ref
    String::from("New York")
}
