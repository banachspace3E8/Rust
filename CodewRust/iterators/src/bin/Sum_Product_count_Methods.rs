//Shishir Khanal
//Dec 26, 2026
//sum(), product(), max(), min(), count()


fn main(){
    let numbers = vec![4, 8, 15, 16, 23, 42];

    //Rust automatically dereferences elements of each iteration
    let total: i32 = numbers.iter().sum();
    println!("{total}");

    let product: i32 = numbers.iter().product();
    println!("{product}");

    let max = numbers.iter().max().unwrap();
    println!("{max:?}");

    let min = numbers.iter().min();
    println!("{min:?}");

    let count = numbers.iter().count();
    println!("{count:?}");

    let numbers = vec![4.6, 8.8, 0.0/0.0, 6.2, f64::NAN];
    let total: f64 = numbers
                        .iter()
                        .filter(|number| !number.is_nan())
                        .copied()
                        .fold(0.0, |total, current| total + current );
    println!("{total:?}");
    //let max: f64 = numbers.iter().max().unwrap();//Bug
    //filter is redundant, max checks for NAN
    let max = numbers
                        .iter()
                        .filter(|number| !number.is_nan())
                        .copied()
                        .reduce(|accumulator, current|{accumulator.max(current)});
    println!("{max:?}");
    
}