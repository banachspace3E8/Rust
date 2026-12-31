//Shishir Khanal
//Dec 31, 2025
//Slices in Rust
// Slice is a reference to a portion of collection type(eg, arrays, tuples)
//Slice doesnt take ownership its borrowing ownership

fn main() {
    let action_hero = String::from("Arnold Schwarzenegger");
    //Start at the byte index and go up to 6 byte index
    let string_reference: &str = &action_hero[0..6];
    //let string_reference: &str = &action_hero[..6]; // start from beginning

    println!("{string_reference}");

    let last_name = &action_hero[7..21];
    //let last_name = &action_hero[7..]; //Go till the last string
    println!("{last_name}");

    let first_name = {
        let action_hero = "Arnold Schwarzenegger";
        &action_hero[0..6]
    };
    println!("{first_name}");

    //String slice length -> count of its bytes, not its characters
    //Usually 1 byte == 1 character so usually its not an issue
    let food: &str = "pizza";
    let pizza_slice = &food[0..3];
    println!("{}", pizza_slice.len());

    let food: &str = "🍕";
    println!("{}", food.len());
    
    //String slices as function params
    do_hero_stuff(&action_hero);
    let another_action_hero = "Sylvester Stallone";
    do_hero_stuff(another_action_hero);

    //Array Slice
    let values = [4, 8, 15, 16, 23, 42];

    let my_slice = &values[..4];
    println!("{my_slice:?}");

    let my_slice = &values[2..4];
    println!("{my_slice:?}");

    let my_slice = &values[2..];
    println!("{my_slice:?}");
    
    //Array slice
    let my_slice = &values[..];
    println!("{my_slice:?}");

    //reference to 6 element array, more stricter
    //if we declare a parameter in a function like this, we would not be able to pass in 5 element array
    let my_slice = &values;
    println!("{my_slice:?}");

    //Deref coercion with Array slices
    let regular_reference = &values;
    let slice_of_three = &values[..3];
    print_length(regular_reference);
    print_length(slice_of_three);

    //Mutable array slices
    let mut my_array = [10, 15, 20, 25, 30];
    let my_slice = &mut my_array[2..4];
    println!("My slice: {:?}", my_slice);

    my_slice[0] = 100;
    println!("My slice: {:?}", my_slice);
    println!("My array: {:?}", my_array);


}

//&String doesnt work for stack string
//Rust will not convert a string slice to a ref string but will convert a ref string to a string slice
//Rust does under the hood: &str -> &String
fn do_hero_stuff(hero_name: &str){
    println!("{hero_name} saves the day");
}

fn print_length(reference: &[i32]){
    println!("{}", reference.len());
}
