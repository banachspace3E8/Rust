//Shishir Khanal
//Dec 21, 2026
//Associated Type - placeholder for a type that is required within a trait

use std::ops::Add;

#[derive(Debug)]
struct Lunch {
    cost: f64,
}

impl Add for Lunch {
    type Output  = Lunch;
    
    fn add(self, rhs: Self) -> Self::Output {
        Self{
            cost: self.cost + rhs.cost,
        }
    }
}

//Associated Type with generic type parameter
fn add_two_numbers<T: Add<Output = T>>(a: T, b: T) -> T{
    a + b
}

fn main(){
    let one = Lunch {cost: 19.99};
    let two = Lunch {cost: 29.99};
    println!("{:?}", one + two);

    let integer_sum = add_two_numbers(1, 2);
    let float_sum = add_two_numbers(1.25, 4.75);
    println!("{integer_sum} and {float_sum}");
}