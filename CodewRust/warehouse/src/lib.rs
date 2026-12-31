//Shishir Khanal
//Jan 10, 2025
//Library Crate

/// Tools for inventory management
pub mod inventory;
/// Tools for order management
pub mod orders;

pub use inventory::{Item, ProductCategory};
pub use inventory::{talk_to_manager, FLOOR_SPACE, MANAGER as INVENTORY_MANAGER};
pub use orders::MANAGER as ORDERS_MANAGER;