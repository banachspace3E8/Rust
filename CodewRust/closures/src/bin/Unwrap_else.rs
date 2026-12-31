//Shishir Khanal
//Dec 24, 2026
//unwrap/else method

fn main(){
    let option = Some("Salami");
    let closure = || "Pizza";
    let food = option.unwrap_or_else(closure);
    println!("{food}");

    let option: Option<&str> = None;
    let pizza_fan = false;
    let closure = || if pizza_fan { "Pizza" }else{ "Hot Pokets" };
    let food = option.unwrap_or_else(closure);
    println!("{food}");
}