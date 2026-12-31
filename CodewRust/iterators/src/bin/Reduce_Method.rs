//Shishir Khanal
//Dec 26, 2026
//reduce(): similar to fold but supplies the iterator's first element as the starter value
//          returns option enum to account for the possibility of an empty iterator

fn main(){
    let earnings = [4, 7, 9, 13];

    let sum = earnings.into_iter().reduce(|total, current| {total + current});
    println!("{sum:?}");

    let address_portions = [
        String::from("123 Elm Street"),
        String::from("Suburbia"),
        String::from("New Jersey")
    ];

    println!("{}", address_portions.join(", "));

    let address = address_portions.into_iter().reduce(|mut accumulator, portion| {
            accumulator.push_str(", ");
            accumulator.push_str(&portion);
            accumulator
    });
    println!("{address:?}");
}