//Shishir Khanal
//Dec 24, 2026
//Fn trait
//Can also pass function to Fn Trait 

fn execute_thrice<F>(mut procedure: F) 
where 
    F: FnMut() 
{
    procedure();
    procedure();
    procedure();
}

fn bake_cake(){
    println!("Hello chocolate");
}

fn main(){
    let mut bosses = vec!["Boris"];
    let closure = || {
        bosses.push("Alexendria");
    };
    execute_thrice(closure);


    let option: Option<Vec<String>> = None;
    let collection = option.unwrap_or_else(Vec::new);
    println!("{:?}", collection);
}