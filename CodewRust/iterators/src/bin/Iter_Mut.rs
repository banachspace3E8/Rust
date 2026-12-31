//Shishir Khanal
//Dec 25, 2026
//iter_mut method
//OWNERSHIP
// for value in collection
// for value in collection.into_iter()

//IMMUTABLE REFERENCES
// for value in &collection
// for value in collection.iter()

//MUTABLE REFERENCES
// for value in &mut collection
// for value in collection.iter_mut()


fn main(){
    let mut flavors = [
        String::from("Chocolate"),
        String::from("Vanilla"),
        String::from("Strawberry")
    ];

    let iterator = flavors.iter_mut();

    for flavor in iterator{ // Or, &mut flavors
        flavor.push_str(" Ice Cream");
    }

    println!("{flavors:?}");
    //println!("{iterator:?}"); wont build

    let mut school_grades = [85, 95, 75, 65];
    for grade in &mut school_grades{
        *grade =- 2; // deref operator
    }
    println!("school_grades:?");
}