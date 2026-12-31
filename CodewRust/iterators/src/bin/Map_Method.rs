//Shishir Khanal
//Dec 26, 2026
//Adapter method: transforms one iterator into another iterator
//Map method: applies a closure to each item in an iterative to arrive at a new iterator of values


fn main(){
    let numbers = vec![4, 8, 15, 16, 23, 42];

    //let my_iterator = numbers.into_iter();
    //let squares = my_iterator.map(|number: i32| number.pow(2));

    //println!("{my_iterator}");
    //println!("{squares:?}");

    for number in numbers.into_iter().map(|number: i32| number.pow(2)){
        println!("Square: {number}");
    }
}