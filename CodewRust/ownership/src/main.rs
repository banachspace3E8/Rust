//Shishir Khanal
//Dec 30, 2025
//Ownership in Rust
//Ownership is a compiler feature that manages memory in Rust
//Every piece of data is going to have an owner (variable, parameter, etc.)
//Owner is responsible for cleaning up the piece of data when it is no longer in use
//Stack: faster but supports constant data at compile time, LIFO (Integers, floating-points, Bool, chars, arrays)
//Heap: slower but supports data at runtime, Memory allocator finds space for data and returns a reference that points to the address
//Purpose of ownership is to assign responsibility for deallocating heap memory
//Ownership primarily exists to reduce duplicate heap data and cleaning up heap data that is no longer needed
fn main() {
    //age is owner of value 33
    let age = 33;
    let is_handsome = true;

    //println!("{is_handsome}")
    //Integers implement copy trait, so when we assign age to new variable time, age still owns the value 33
    let time = 2025;
    let year = time;

    println!("The time is {time}. It is the year {year}");

    //String Type
    //When we have strings which value we can know at compile time, we use string slices (&str)
    let food = "pasta";
    //When we have strings which value we can only know at runtime, we use
    let text = String::new();
    let candy = String::from("KitKat");

    //push_str
    let mut name = String::from("Boris");
    println!("{name}");
    //This will create data on both heap and stack
    //On Stack: Reference to the data in Heap, length of the string(5 bytes), and the capacity of the string (eg; 10 bytes)
    //On Heap: Actual string data
    name.push_str(" Pask");
    println!("{name}");

    name.push_str(" haver");
    println!("{name}");

    //Moves -> Transfer of ownership
    //Heap string do not implement copy trait
    let person = String::from("Boris");
    println!("{person}");
    let genius = person;
    //When we assign person to genius, Rust moves ownership of the heap data from person to genius and person becomes out of scope
    //println!("{person}"); //This will throw an error

    //drop function
    //Stack memory doesnt work with drop function
    let person = String::from("Boris");
    drop(person);
    //println!("{person}"); //This will throw an error

    //Clone Method
    let person = String::from("Boris");
    let genius = person.clone();

    //References and Borrowing
    let my_stack_value = 2;
    let my_integer_reference = &my_stack_value;

    let my_heap_value = String::from("Toyota");
    let my_heap_reference = &my_heap_value;

    //In rust, the pointer is guarenteed to have a valid value while it is being used
    //In other language, the value may/maynot be there or have a valid value while being used
    //References must never outlive their referent

    //Dereference operator
    //Even if we remove (*), it still  prints the value
    //Rust implements the display trait so that it displays the value the references point to
    println!("{}", *my_integer_reference);
    println!("{}", *my_heap_reference);

    //String literals
    /*
    String - Dynamic piece of text stored on the heap at runtime

    &String ("ref string") - A reference to a heap string

    str - A hardcoded, read-only piece of text encoded in the binary

    &str ("ref str") - A reference to the text in the memory that has loaded the binary file 
     */
    let ice_cream = "Cookies and Cream";
    println!("{}", ice_cream);

    //Copy trait with references
    //No movement of refeences, only copy of reference
    //Because stack implements copy trait
    let dessert = ice_cream;
    println!("{ice_cream} {dessert}");

    //Ownership for functions and params
    let apples = 6;
    print_my_value(apples);
    println!("{apples} is still valid");

    let oranges = String::from("Mandarins");
    print_my_value_s(oranges);
    //value becomes the owner of string and oranges will becomes invalid
    //println!("{oranges} is still valid"); // This will throw an error

    //Mutable Parameters
    let burger = String::from("Cheese Burger");
    add_fries(burger);
    //burger is no longer valid here since ownership was moved to add_fries function
    //println!("{burger}"); //This will throw an error

    //Return values
    let cake = bake_cake();
    println!("Now I have a {cake} cake.");

    let mut current_meal = String::new();
    current_meal = add_flour(current_meal);




}

fn print_my_value(value: i32) {
    println!("Your value is: {value}");
}

fn print_my_value_s(value: String) {
    println!("Your value is: {value}");
}

fn add_fries(mut meal: String){
    meal.push_str(" and Fries");
    println!("{meal}");
}

fn bake_cake() -> String {
    String::from("Chocolate Cake") //Returning ownership to the caller
}

fn add_flour(mut meal: String)-> String{
    meal.push_str(" and Flour");
    meal
}