//Shishir Khanal
//Dec 28, 2026
//Rand library in Rust
//rng -> random number generator, Rng -> Trait
use rand::{rng, Rng, random, seq::SliceRandom};

fn main() {
    let random_float = random::<f64>();
    println!("{}",random_float * 100.0);

    let random_int = random::<u32>();
    println!("{}",random_int);

    let mut my_rng = rng();
    let my_random_float = my_rng.random::<f64>();
    let random_float = rand::random::<f64>();
    println!("{}",my_random_float);

    let ten_random_values = (0..10).map(|_| my_rng.random::<i8>()).collect::<Vec<i8>>();
    println!("{:?}",ten_random_values);

    let random_number = my_rng.random_range(29..53);
    println!("{:?}",random_number);

    println!("{}", my_rng.random_bool(0.5));//50% chance of getting true

    println!("{}", my_rng.random_ratio(1, 2));//1 in 2 chance of getting true

    //Randomizing vector elements
    let mut my_rng = rng();

    let mut candies = vec![
        "Sour Patch Kids",
        "Kit kat",
        "Twix",
        "Snickers",
        "Starburst"
    ];

    candies.shuffle(&mut my_rng);
    println!("{:?}", candies);
}
