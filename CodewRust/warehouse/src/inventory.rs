//Shishir Khanal
//Jan 10, 2025
//Inventory module
//Submodule -> A module that lives under another module
//Absolute path starts from crate root (main.rs file location)
//Relative path starts from the current module

pub mod products;
pub use products::{Item, ProductCategory};

pub const FLOOR_SPACE: i32 = 10000;
pub const MANAGER: &str = "Ivan Inventory";


pub fn talk_to_manager(){
    //println!("Hey {}, how's your coffee?", MANAGER);
    println!("Hey {}, how's your coffee? What do you think of {:?}", 
                crate::inventory::MANAGER,
                ProductCategory::Ladder); //Abs path
    println!("{:?}", products::ProductCategory::Ladder); 
}


//Product submodule declared inline
// mod products{
//     #[derive(Debug)]
//     pub enum ProductCategory{
//         Ladder,
//         Hammer
//     }

//     #[derive(Debug)]
//     pub struct Item{
//         pub name: String,
//         pub category: ProductCategory,
//         pub quantity: u32
//     }

// }
