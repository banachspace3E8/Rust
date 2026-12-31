//Shishir Khanal
//Jan 10, 2025
//Project structure is Rust
//Package -> Folder that contains cargo.toml file
//Crate-> Collection of Rust code that produces an executable or a library
//Binary Crate -> compiles to an executable
//Library Crate -> exports functionalty for other Rust programs to share and use (Doesn't have a main function)
//If /src/main.rs exists, cargo creates a binary crate, if /src/lib.rs exists cargo will create library crate
//Module -> Organizational container that encapsulates related code
//main.rs is the crate root -> base/foundation of a crate
//Ways to declare a module:
//1. Declare inline with curly braces
//2. Declare the module in a file with a module name '<module_name>.rs'
//3. Declare a module in a directory with a module name, and have the directory contain a mod.rs file
// when top enum is public, all its variants are publicly available
//When a struct is made public, the fields have to be explicitly made public
//'use' keyword -> brings name into the current scope. Creates a "shortcut" to a name in a nested module
//Dependencies -> External library crate that we pull into our project
//Standard Library -> Collection off modules built in Rust
//Glob Operator -> * -> imports all the public name from a particular module

//mod inventory;
//mod orders;

// use std::{fmt, 
//     io::{stdin, stdout}
// };
//use std::prelude::v1::*; // Not recommended

use fake::{Fake, Faker};

use warehouse::{Item, ProductCategory, FLOOR_SPACE, INVENTORY_MANAGER, ORDERS_MANAGER, talk_to_manager};

//Use keyword depends on 'mod inventory'
//pub use inventory::{Item, ProductCategory}; //Only works if 'pub use' is present in inventory.rs
//use inventory::{talk_to_manager, FLOOR_SPACE, MANAGER as INVENTORY_MANAGER};
//use orders::MANAGER will not work due to duplicate name conflict
//use inventory::products::{Item, ProductCategory};
//use inventory::products::{self, ProductCategory}; // self -> what ever construct the keyword is nested within
//use inventory::products::{Item, ProductCategory};
//use orders::MANAGER as ORDERS_MANAGER; //Using alias works

//Compiler raises an error if it finds multiple definitions of a same module
//mod orders {}


fn main() {
    //Duplicate names can live within its separate module/namespace
    // println!("The manager of our inventory is  {}", inventory::MANAGER);
    // println!("The manager of our orders is  {}", orders::MANAGER);
    println!("Out managers are {} and {}. We have {} sq ft of floor space", 
    INVENTORY_MANAGER, // Relative path inventory::MANAGER, Absolute path crate::inventory::MANAGER is also valid
    ORDERS_MANAGER,
    FLOOR_SPACE
    );
    
    talk_to_manager();

    let favourite_category =  ProductCategory::Hammer;           // inventory::products::ProductCategory::Hammer
    println!("My favourite category of item is {favourite_category:?}");

    let tall_ladder = Item::new(String::from("Ladder-o-matic 2000"), favourite_category, 100);
    println!("{:#?}", tall_ladder);

    let fake_item: Item = Faker.fake();
    println!("{:#?}", fake_item);

    let random_category: ProductCategory = Faker.fake();
    println!("{:#?}", random_category);

}
