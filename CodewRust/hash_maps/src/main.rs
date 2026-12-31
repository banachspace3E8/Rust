//Shishir Khanal
//Jan 19, 2026
//Hash maps in Rust
//Hash map is a collection type that consists of a key and a value pair
//Key has to be unique value can be duplicate
//Establish connections, order doesnt matter between values
//Hash Map type lives on heap, reassigning a hash map moves the ownership to the new variable
//Hash map is the owner of the key and value types it holds
//Hash set is a collection of unique values only, avoids duplicates
//Use square bracket to access a value by a key

//'::' is scope resolution operator
use std::collections::{HashMap, HashSet};

fn main() {
    let mut menu: HashMap<String, f64> = HashMap::new();

    menu.insert(String::from("Steak"), 29.99);
    menu.insert(String::from("Tuna"), 29.99);
    menu.insert(String::from("Burger"), 14.99);

    println!("{menu:?}");

    let mut country_capitals: HashMap<&str, &str> = HashMap::new();
    let mut country_capitals = HashMap::<&str, &str>::new();

    country_capitals.insert("France", "Paris");
    country_capitals.insert("Japan", "Tokyo");

    println!("{:?}", country_capitals);

    //Remove method
    let data = [
        ("Bobby", 7),
        ("Grant", 4),
        ("Kevin", 9),
    ];
    let mut years_at_company = HashMap::from(data); //infer data type from the data
    println!("{:?}", years_at_company);

    let ben = years_at_company.remove("Grant"); //Outputs option Enum
    println!("{:?}", ben);
    println!("{:?}", ben.unwrap());

    println!("{:?}", years_at_company);

    let ben = years_at_company.remove("Grant"); //Returns None
    println!("{:?}", ben); //Calling Unwrap on None will cause panic

    //Ownership
    let mut coffee_pairings: HashMap<&str, &str> = HashMap::new();
    let drink = String::from("Lattee");
    let milk = String::from("Oat Milk");
    coffee_pairings.insert(&drink, &milk);
    coffee_pairings.insert("Flat White", "Almond Milk"); //deref coercion
    //println!("{}, {}", drink, milk); //This will cause error as the ownership has moved to the hash map //references are used to avoid this issue
    println!("{:?}", coffee_pairings);

    //Acces a value by key
    //let value  = coffee_pairings["Cappuccino"]; //Rust panicks if the key doesnt exist
    //let value  = coffee_pairings.get("Cappuccino"); //Ref to a string slice Option Enum
    let value  = coffee_pairings
                                    .get("Cappuccino")
                                    .copied()
                                    .unwrap_or("Unknown Milk"); 
    println!("{}", value);

    //Overwriting values
    coffee_pairings.insert("Lattee", "Pistachio Milk"); //Overwrites the previous value
    println!("{:?}", coffee_pairings);

    //entry method
    //Entry enum {occupied(key exists), vacant(Key doesnt exist)}
    coffee_pairings.entry("Lattee").or_insert("Oat Milk"); //Inserts oat milk only if the key doesnt exist
    coffee_pairings.entry("Cappuccino").or_insert("Coconut Milk");
    println!("{:?}", coffee_pairings);

    //Hash set
    let mut concert_queue: HashSet<&str> = HashSet::new();
    println!("{:?}", concert_queue);

    concert_queue.insert("Molly");
    concert_queue.insert("Ethan");
    println!("{:?}", concert_queue);
    println!("{:?}", concert_queue.len());

    concert_queue.insert("Molly");
    println!("{:?}", concert_queue);

    println!("{}", concert_queue.remove("Ethan"));
    println!("{}", concert_queue.remove("Franny"));
    println!("{:?}", concert_queue);

    println!("{}", concert_queue.contains("Molly"));
    println!("{}", concert_queue.contains("Franny"));
    println!("{:?}", concert_queue);

    println!("{:?}", concert_queue.get("Molly"));
    println!("{:?}", concert_queue.get("Joe"));
    println!("{:?}", concert_queue);

    //Hashset operations
    let mut concert_queue2: HashSet<&str> = HashSet::new();
    let mut movie_queue: HashSet<&str> = HashSet::new();

    concert_queue2.insert("Borris");
    concert_queue2.insert("Dora");

    movie_queue.insert("Borris");
    movie_queue.insert("Ethan");

    println!("{:?}", concert_queue2.union(&movie_queue));
    println!("{:?}", movie_queue.union(&concert_queue2));

    println!("{:?}", concert_queue2.difference(&movie_queue)); //Unique to concert queue 2
    println!("{:?}", movie_queue.difference(&concert_queue2));

    println!("{:?}", concert_queue2.symmetric_difference(&movie_queue)); //Unique to each but not both
    println!("{:?}", movie_queue.symmetric_difference(&concert_queue2));

    println!("{:?}", concert_queue2.is_disjoint(&movie_queue)); //No common elements
    println!("{:?}", movie_queue.is_disjoint(&concert_queue2));   

    println!("{:?}", concert_queue2.is_subset(&movie_queue)); //All elements of concert queue 2 are in movie queue

    let mut attendees: HashSet<&str> = HashSet::new();
    attendees.insert("Borris");
    println!("{:?}", concert_queue2.is_superset(&attendees)); //All elements of attendees are in concert queue 2



}
