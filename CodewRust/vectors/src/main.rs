//Shishir Khanal
//Jan 10, 2025
//Vectors in Rust
//Vector values are written contiguously in memory
//Can grow and shrint at runtime
//Rust stores vectors on heap at runtime
//Sequential collection of homogeneous elements
//If the length is not expected to change use array
//Implement debug trait, doesnt implement display trait
//get method -> extract a vector element by index position. Returns an Option enum
//Vector capacity -> Max # of elements that the vector can contain
//When we use the current capacity, Rust finds new bigger location on the heap and move the contents there
//Sometimes adding an element can change the memory address of all the elements
//Cant have multiple references if we have a mutable reference to a value

fn main() {
    let pizza_diameters: Vec<i32> = Vec::new(); // Vec::<i32>::new()
    println!("{pizza_diameters:?}");

    let pastas: Vec<&str> = Vec::new();
    println!("{pastas:?}");

    //vec![]
    let pizza_diameters: Vec<i32> = vec![8, 10, 12, 14];
    let pastas = vec!["Rigatoni", "Angel Hair", "Fettucine"];
    println!("{pizza_diameters:?}");
    println!("{pastas:?}");

    // Adding removing elements
    let mut pizza_diameters = vec![8, 10, 12, 14];
    pizza_diameters.push(16);
    pizza_diameters.push(16); //Add at end
    println!("{pizza_diameters:?}");

    pizza_diameters.insert(0,4);
    println!("{pizza_diameters:?}");
    
    //pop
    let last_pizza_diameter = pizza_diameters.pop(); // pops last value,  If no elements left, returns 'None'
    println!("{last_pizza_diameter:?}");
    println!("{pizza_diameters:?}");

    //remove
    let third_diameter_from_start = pizza_diameters.remove(2);
    println!("{third_diameter_from_start}");
    println!("{pizza_diameters:?}");

    //pizza_diameters.remove(2); //gives a compilation error due to index being greater than length of vector

    let pepperoni = String::from("Pepperoni");
    let mushroom = String::from("Mushroom");
    let sausage = String::from("Sausage");
    let mut pizza_toppings = vec![pepperoni, mushroom, sausage];
    //println!("{pepperoni}"); //ownership moves to pizza_toppings
    //let value = pizza_toppings[2]; //This causes movement of partial ownership, Rust doesnt like it
    let reference = &pizza_toppings[2];
    println!("{reference}");

    let pizza_slice = &pizza_diameters[1..3]; 
    println!("{pizza_slice:?}");
    
    let pizza_slice = &pizza_toppings[1..]; 
    println!("{pizza_slice:?}");

    let option = pizza_toppings.get(2);
    //let option = pizza_toppings.get(50); //Returns none variant

    match option {
        Some(topping) => println!("The topping is {topping}"),
        None => println!("No value at that index position")
    }

    //Ownership
    //If you have a mutable ref like push() method line, you cant have any other coexisting references at the same time
    //Lifetimes
    // let mut delicious_toppings = pizza_toppings; //transfer ownership to delicious_toppings
    // let topping_reference = &delicious_toppings[1];
    // delicious_toppings.push(String::from("Olives"));
    //println!("The topping is {topping_reference}");

    //Writing to vector
    pizza_toppings[1] = String::from("Olives");
    println!("{pizza_toppings:#?}");

    //You can have any number of immutable references to a value, you cant have more than one mutable reference
    let target_topping = &mut pizza_toppings[2]; // Allows updating string within the vector
    //let another_topping = &pizza_toppings[2]; //this wil be prohibited
    target_topping.push_str(" and Meatballs");
    //Works due to lifetimes feature in rust, observe last location where a ref is used, Lifetime is lines 82, 85
    //This ref is safe
    let another_topping = &pizza_toppings[2]; 
    println!("{another_topping:#?}");
    println!("{pizza_toppings:#?}");

    //Vector capacity
    let mut seasons: Vec<&str> = Vec::with_capacity(4);
    println!("Length: {}, Capacity: {}", seasons.len(), seasons.capacity());

    seasons.push("Summer");
    seasons.push("Fall");
    seasons.push("Winter");
    seasons.push("Spring");
    println!("Length: {}, Capacity: {}", seasons.len(), seasons.capacity());

    seasons.push("Summer");
    println!("Length: {}, Capacity: {}", seasons.len(), seasons.capacity());


}
