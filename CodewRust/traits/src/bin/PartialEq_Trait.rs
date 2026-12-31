//Shishir Khanal
//Dec 21, 2026
//Partial Equality trait establishes equality between two values
//By customizing concrete type we pass to Rhs generic part of partial eq trait,
//we can define equality with different type
//Equality trait is a sub trait of partial equality trait
//  reflexive: a ==a 
//  symmetrix: a == b implies b == a (also required by PartialEq)
//  transitive: a ==b and b == c implies a == c (also required by PartialEq)
// f32, f64 will implement partialeq supertrait but do not implement eq trait
struct BusTrip{
    origin: String,
    destination: String,
    time: String
}

impl BusTrip{
    fn new(origin: &str, destination: &str, time: &str) -> Self{
        Self{
            origin: origin.to_string(),
            destination: destination.to_string(),
            time: time.to_string(),
        }
    }
}

#[derive(PartialEq, Eq)]
struct Flight{
    origin: String,
    destination: String,
    time: String
}

impl Flight{
    fn new(origin: &str, destination: &str, time: &str) -> Self{
        Self{
            origin: origin.to_string(),
            destination: destination.to_string(),
            time: time.to_string(),
        }
    }
}

// impl PartialEq for Flight{
//     fn eq(&self, other: &Self) -> bool {
//         self.origin == other.origin && self.destination == other.destination
//     }
// }

//Cant compare BusTrip to BusTrip
impl PartialEq<BusTrip> for Flight{
    fn eq(&self, other: &BusTrip) -> bool {
        self.time == other.time
    }
}

fn main () {
    let a = Flight::new("New York", "London", "08::00");
    let b = Flight::new("New York", "London", "23::20");
    let c = Flight::new("New York", "Los Angeles", "08::00");
    let d = Flight::new("New York", "London", "08::00");
    println!("{}", a == b);
    println!("{}", a.eq(&b));
    println!("{}", a.ne(&b));
    println!("{}", a == c);
    println!("{}", a == d);

    let e = BusTrip::new("Los Angeles", "Tokyo", "08::00");
    println!("{}", a == e); 

    //Equality Trait
    let f = Flight::new("New York", "London", "08::00");
    let g = Flight::new("New York", "London", "08::00");
    println!("{}", a == f);
    println!("{}", a == g);
    println!("{}", g == f);

    //let division = 0.0 / 0.0; is a NAN but is defined as f64 type(NAN != NAN)
    let division = 0.0 / 0.0;
    println!("{}", division);

    let value = 3.14;
    println!("{}", value == value);
    println!("{}", division == division);
}