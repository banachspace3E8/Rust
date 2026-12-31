//Shishir Khanal
//Dec 24, 2026
//Dangling References - Ref to data that no longer exists
//Functions cant return references to owned values/params
//they can return the value itself

// fn create() -> &i32{
//     let age = 100;

//     &age
// }

// fn create_slice(items: Vec<i32>) -> &[i32] {
//     //Lifetime of items will end at the end of scope of the function
//     &items
// }

fn main() {
    let some_cities = {
        let cities = vec![
        String::from("London"),
        String::from("New Jersey"),
        String::from("Barcelona")
        ];
    
    //return the reference to fav cities
    //doesnt work because borrowed ref cant outlive the vector scope
    //&cities[0..2]
    };

    let cities = vec![
        String::from("London"),
        String::from("New Jersey"),
        String::from("Barcelona")
        ];
    let favourite_cities = &cities[0..2];
    println!("{favourite_cities:?}");
    let places = cities;
    //Rust needs to guarentee there are no dangling references for the entire durating of favourite cities references
    //Cant gurantee that: referant of cities gets invalidated at above line
    //Print statement below is invalid, code compiles file if you comment line below
    //println!("{favourite_cities:?}");

    //create_slice(items);
}