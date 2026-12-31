//Shishir Khanal
//Jan 10, 2025
//Multiple binary crate

use warehouse::{Item, ProductCategory, FLOOR_SPACE, INVENTORY_MANAGER, ORDERS_MANAGER, talk_to_manager};

/// Get a summary of our current managers
fn main(){
    println!("Out managers are {} and {}. We have {} sq ft of floor space", 
    INVENTORY_MANAGER,
    ORDERS_MANAGER,
    FLOOR_SPACE
    );
}