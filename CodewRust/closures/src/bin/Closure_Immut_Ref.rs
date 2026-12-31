//Shishir Khanal
//Dec 24, 2026
//Nested functions cannot be accessed outside its scope

fn main(){
    let multiplier = 5;

    let multiply_by = |value| value * multiplier;
    println!("{}", multiply_by(3 as u8));

    let numbers = vec![4, 8, 15, 16, 23, 42];
    //println!("{:?}", numbers);

    let print_numbers = || println!("{:?}", numbers);
    print_numbers();
    //Ownership is not moved from numbers, its borrowing an immutable ref at point of declaration
    println!("{:?}", numbers);
}