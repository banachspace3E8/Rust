
const TAX_RATE: f64 = 7.25;

type Meters = i32;

#[allow(unused_variables)]
fn main() {
    let apples = 50;
    let oranges = 14 + 6;
    //Compiler ignores that this variable is unused
    let _fruits = apples + oranges;

    //println!("This year my garden has {} apples and {oranges} oranges.", apples);
    println!("This year my garden has {0} apples and {1} oranges. I can't believe I have {0} apples", apples, oranges);

    //Variables are immutable by default
    //Type of data cant change
    let mut gym_reps = 10;

    gym_reps = 15;

    //Variable shadowing -> redeclaring a variable with the same name
    let grams_of_protein = "100.345";


    let grams_of_protein: f32 = 100.345;


    let grams_of_protein = 100;

    //Block and scope
    let coffee_price = 5.99;
{
    println!("The price of coffee is ${}", coffee_price);

    let cookie_price = 1.99;
}
    //println!("The price of a cookie is ${}", cookie_price); // gives compiler error

println!("The tax rate is {}%", TAX_RATE);

//Type Alias
let mile_race_length: Meters = 1600;
let two_mile_race_length: Meters = 3200;

//Compiler Directives
#[allow(unused_variables)]
let cookie_price = 1.99;
}
