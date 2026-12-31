//Shishir Khanal
//Feb 3, 2026
//Traits in Rust; Trait -> Distinguishing quality/characteristic
//Usb stick, garage and book shelf all have a trait of storage
//A contract that describes functionality that a type should have
//A trait definition declares the method(s) that a type implementing that trait must have (offers consistency across different types)
//Once define a trait we canimplement on struct and enum types
//Multiple types can implement a same trait
//A type can implement multiple traits

//If a type chooses to implement the accomodation trait, it must define a get_description method that accepts an immutable ref to self and returns a String
//If a type fails to do that, the compiler will raise an error

//In rust you cannot rely on trait definition version and then add on to it, you choose either or
//Trait bound -> Requires a generic type implement a specific trait
//Trait object -> Instance of a type that implements a particular trait whose methods will be accessed at runtime using "dynamic dispatch" feature
//Trait must be in scope to use its definitions
use traits::lodging::{AirBnB, Hotel, Accomodation, Description};
use traits::utils::{book_for_one_night, mix_and_match};

//Super Trait
trait Investment<T> {
    fn amount(&self) -> T;

    //Setter writes a piece of data
    //fn set_amount(&mut self, new_amount: f64);

    fn double_amount(&mut self);
}

trait Taxable: Investment<f64> {
    const TAX_RATE: f64 = 0.25; //Associated constant

    //Getter method retrieves a piece of data
    fn tax_bill(&self) -> f64 {
        self.amount() * Self::TAX_RATE
    }
}

#[derive(Debug)]
struct Income{
    amount: f64
}

impl Investment<f64> for Income{
    fn amount(&self) -> f64 {
        self.amount
    }

    fn double_amount(&mut self){
        self.amount *= 2.0;
    }
}

impl Taxable for Income{}

#[derive(Debug)]
struct Bonus{
    value:f64
}

impl Investment<f64> for Bonus{
    fn amount(&self) -> f64 {
        self.value
    }

    fn double_amount(&mut self){
        self.value *= 2.0;
    }
}

impl Taxable for Bonus{
    const TAX_RATE: f64 = 0.50; //Overrides constant in trait definition
}

#[derive(Debug)]
struct QualityTime{
    minutes: u32,
}

impl Investment<u32> for QualityTime{
    fn amount(&self) -> u32 {
        self.minutes
    }

    fn double_amount(&mut self){
        self.minutes *= 2;
    }
}

fn main() {
    // let mut hotel = Hotel::new("The Luxe");
    // println!("{}", hotel.get_description());
    // hotel.book("Piers", 5);
    // println!("{:#?}", hotel);
    //let mut hotel = Hotel::new("The Luxe");
    //let mut hotel = choose_best_place_to_stay();
    //println!("{}", hotel.get_description());
    // book_for_one_night(&mut hotel, "Amanda");
    // println!("{:#?}", hotel);

    //let mut airbnb = AirBnB::new("Alice");
    //println!("{}", airbnb.get_description());
    //airbnb.book("Piers", 3);
    // book_for_one_night(&mut airbnb, "Peter");
    // println!("{:#?}", airbnb);

    //mix_and_match(&mut hotel, &mut airbnb, "Piers");
    //mix_and_match(&mut hotel, &mut airbnb, "Piers");

    //println!("{hotel:#?}  {airbnb:#?}");

    // let hotel1 = Hotel::new(String::from("The Luxe"));
    // println!("{}", hotel1.summarize());

    // let hotel2 = Hotel::new("The Golden Standard");
    // println!("{}", hotel2.summarize());

    //let hotel3 = Hotel::new(vec!["A hotel", "Another Hotel"]);
    //println!("{}", hotel3.summarize());  //vector doesnt implement Display hence error

    //Trait object
    let mut hotel = Hotel::new(String::from("The Luxe"));
    let mut airbnb = AirBnB::new("Peter");
    //Static dispatch -> compiler knows method and type to be invoked at compile time
    //Dynamic slower than static dispatch
    let stays: Vec<&dyn Description> = vec![&hotel, &airbnb]; 
    println!("{}", stays[0].get_description());
    println!("{}", stays[1].get_description());

    let mut stays: Vec<&mut dyn Accomodation> = vec![&mut hotel, &mut airbnb]; 
    stays[0].book("Piers",  1);
    stays[1].book("Amanda",  3);
    //println!("{:#?}", hotel);
    //println!("{:#?}", airbnb);

    //Associated constant- constant declared within a trait
    let mut income = Income { amount: 50000.0 };
    println!("Total tax owed: {:.2}", income.tax_bill());
    income.double_amount();
    println!("Total tax owed: {:.2}", income.tax_bill());

    let mut bonus: Bonus = Bonus { value: 10000.0 };
    println!("Bonus tax owed: {:.2}", bonus.tax_bill());
    bonus.double_amount();
    println!("Bonus tax owed: {:.2}", bonus.tax_bill());

    //Supertrait -> Trait from which another trait inherits, child trait is subtrait
    let mut rust_programming_time = QualityTime { minutes: 1000 };
    println!("Relaxation Time: {} mins", rust_programming_time.amount());
    rust_programming_time.double_amount();
    println!("Relaxation Time: {} mins", rust_programming_time.amount());
}


