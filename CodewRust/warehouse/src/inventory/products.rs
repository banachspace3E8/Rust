//Shishir Khanal
//Jan 10, 2025
//Products submodule in Rust
use fake::Dummy; // Trait

// Instantiate dummy(pre-filled values for the field / randomly chosen variant) version of enum
/// A category of product that our business sells
#[derive(Debug, Dummy)] 
pub enum ProductCategory{
    Ladder,
    Hammer
}

/// A concrete item in stock within our warehouse
#[derive(Debug, Dummy)]
pub struct Item{
    pub name: String,
    pub category: ProductCategory,
    pub quantity: u32
}

impl Item {
    /// Create a new Item
    pub fn new(name: String, category: ProductCategory, quantity: u32) -> Self {
        super::talk_to_manager(); //Child module has access to parent module contents 
        Self{
            name, 
            category,
            quantity
        }
    }
}