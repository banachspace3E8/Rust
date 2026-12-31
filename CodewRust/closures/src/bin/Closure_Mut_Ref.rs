//Shishir Khanal
//Dec 24, 2026
//Closures that capture mutable ref

fn main(){
    let mut numbers = vec![4, 8, 15, 16, 23, 42];
    let mut add_number = || numbers.push(100); // mutable borrow
    //println!("{:?}", numbers); //Cant have another ref once you have a single mutable ref to a value
    add_number();
    add_number();
    println!("{:?}", numbers);
}