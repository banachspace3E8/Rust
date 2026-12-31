//Shishir Khanal
//Dec 26, 2026
//partition(): groups and returns the values for which the closure returns true and none for which the closure returns false


fn main(){
    let numbers = [4, 8, 25, 16, 23];

    let (evens, odds):(Vec<i32>, Vec<i32>) = numbers.into_iter().partition(|number|{
        number % 2 == 0
    });
    println!("{evens:?} {odds:?}");
}