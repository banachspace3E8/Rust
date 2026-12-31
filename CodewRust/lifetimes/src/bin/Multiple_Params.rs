//Shishir Khanal
//Dec 24, 2026
//Enforcing Lifetimes when there are multiple params

//to avoid dangling reference, for some shared lifetime that first and second share, return value must be contained within that region of code
fn longest<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() > second.len(){
        first
    }else{
        second
    }
}



// fn choose_favourite<'a, 'b>(first: &'a str, second: &'b str) -> &'a str {
//     let some_condition = true;
//     if some_condition{
//         first
//     } else {
//         second
//     }
// }


fn main(){
    let first = String::from("Orlando");
    let result = {
        let second = String::from("San Francisco");
        //longest(&first, &second)
        //println!("{result:?}");
    };
    
}