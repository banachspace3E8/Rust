    /* 
    Multi Line Comment
    Author: Shishir
    Jan 3, 2025
    Generics in Rust
    Generic -> a type argument, a placeholder for a future type
    Compiler in the final code creates multiple independent functions based on the usage of generics -> monomorphization(compile time process)
    //Turbofish operator '::<i32>'
     */

#[derive(Debug)]
struct DeliSandwich{
    
}

fn identity<T>(value: T) -> T{
        value
}

// fn identity_i32(value: i32) -> i32{
//     value
// }
// fn identity_bool(value: bool) -> bool{
//     value
// }

//Multiple Generics
fn make_tuple<T>(first: T, second: i32) -> (T, i32){
    (first, second)
}

//First and second args must be same type
fn make_tuple_same_type<T>(first: T, second: T) -> (T, T){
    (first, second)
}

fn make_tuple_different_type<T, U>(first: T, second: U) -> (T, U){
    (first, second)
}
#[derive(Debug)]
//Generics in Structs
struct TreasureChest<T>{
    captain: String,
    treasure: T,
}
//Any methods defined here will not exist on functions defined with any other types than String
impl TreasureChest<String>{
    fn clean_treasure(&mut self){
        self.treasure = self.treasure.trim().to_string();
    }
}
//Valid for three element array of string slices
impl TreasureChest<[&str; 3]>{

    fn amount_of_treasure(&self) -> usize {
        self.treasure.len()
    }
}

//Ability to define methods for any type T
//Define the following methods for all TreasureChest structs for generic type T
impl<T> TreasureChest<T>{
    fn capital_captain(&self) -> String {
        self.captain.to_uppercase()
    }
}

//Generics in Enums
enum CheeseSteak<T>{
    Plain,
    Topping(T)
}

fn main() {
    
    //println!("{}", identity(5));
    println!("{}", identity::<i32>(5));
    println!("{}", identity::<i8>(5));
    println!("{}", identity::<u32>(5));
    //println!("{}", identity(13.14));
    println!("{}", identity::<f64>(13.14));
    println!("{}", identity(true));
    println!("{}", identity("hello"));
    println!("{}", identity(String::from("World")));
    //println!("{:?}", identity(DeliSandwich{}));
    println!("{:?}", identity::<DeliSandwich>(DeliSandwich{}));

    //Multiple Generics
    make_tuple("hello", 5);
    make_tuple_same_type("hello", "world");
    //make_tuple_same_type("hello", 5); //Doesnt work
    make_tuple_same_type(5, 10);

    make_tuple_different_type(5, "Hello");

    //Generics in Struct
    //clean_treasure() method doesnt exist for gold chest
    let gold_chest = TreasureChest {
        captain: String::from("Firebeard"),
        treasure: "Gold"
    };
    //println!("{:?}", gold_chest);
    println!("{:?}", gold_chest.capital_captain());

    let mut silver_chest = TreasureChest {
        captain: String::from("Bloodsail"),
        treasure: String::from("    Silver    ")
    };
    silver_chest.clean_treasure();
    println!("{:?}", silver_chest.capital_captain());

    let special_chest = TreasureChest{
        captain: String::from("Bootyplunder"),
        treasure: ["Gold", "Silver", "Platinum"]
    };
    println!("{}",special_chest.amount_of_treasure());
    println!("{:?}", special_chest.capital_captain());

    //Generics in Enums
    let mushroom = CheeseSteak::Topping("mushroom");
    let onions = CheeseSteak::Topping("onions".to_string());
    let topping = "bacon".to_string();
    let bacon = CheeseSteak::Topping(&topping);
    //Need to explicitly annotate the generic type
    let mut plain: CheeseSteak<String> = CheeseSteak::Plain;
    plain = CheeseSteak::Topping("sausage".to_string());

}
