//Shishir Khanal
//Dec 28, 2025
//Functions in Rust
//Parameter  -> name of expected input, argument is the value passed
fn main() {
    open_store("Brooklyn");
    bake_pizza(20, "pepperoni");
    swim_in_profit();
    open_store("Queens");
    bake_pizza(5, "mushroom");

    let result = square(5);
    println!("The square of 5 is: {}", result);

    let result = square(13);
    println!("The square of 13 is: {}", result);

    let result1 = mystery();

    let multiplier = 3;
    let calculation = {
        let value = 5 + 4;
        value * multiplier
    };
    println!("{calculation}");

}

fn open_store(neighbourhood: &str){
    println!("Opening my pizza store in {}!", neighbourhood);
}

fn bake_pizza(number: i32, topping: &str){
    println!("Baking {number} {topping} pizzas!");
}

fn swim_in_profit(){
    println!("So much $$$, so little time!");
}

fn square(number: i32)-> i32 {
    number * number
}

//Unit-> Empty tuple
fn mystery(){
    println!("This function returns nothing!");
}