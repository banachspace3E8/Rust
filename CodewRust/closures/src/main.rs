//Shishir Khanal
//Dec 24, 2026
//Nested functions cannot be accessed outside its scope
//Closures - Can capture values from outside their scope
//Closures are not designed for external use

fn main() {
    let multiplier = 5;

    // fn multiply_by(value: i32) -> i32 {
    //     value * multiplier
    // }

    let multiply_by = |value: i32| -> i32 {
        return value * multiplier;
    };

    println!("{}", multiply_by(2));

    let product = |a: i32, b: i32| -> i32 {
        println!("Calculating product for you");
        return a * b;
    };

    println!("{}", product(3, 10));
    println!("{}", product(5, 6));
    
    let multiplier_ = 5;

    let m_by = |value| value * multiplier_ ;
    println!("{}", m_by(3 as u8));
    //println!("{}", m_by(1000)); it will be inferred from first indication so 1000 will not compile as its out of bounds for u8

    let mirror = |value| value;
    println!("{}", mirror("Why"));
    //println!("{}", mirror(10));
}
