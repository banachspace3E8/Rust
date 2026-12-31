//Shishir Khanal
//Jan 10, 2025
//Multiple binary crate

use fake::{Fake, Faker};

use warehouse::ProductCategory;

/// Multiple binary crates: Create a fictional product category
fn main(){
    let random_category: ProductCategory = Faker.fake();
    println!("{:?}", random_category);
}