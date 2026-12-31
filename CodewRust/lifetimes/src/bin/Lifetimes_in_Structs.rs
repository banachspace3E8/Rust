//Shishir Khanal
//Dec 24, 2026
//Lifetimes in Structs

#[derive(Debug)]
struct TrainSystem<'a>{
    name: &'a str,
}

fn main(){
    let name = String::from("NJ Transit");
    
    let nj_transit = TrainSystem{name: &name};

    println!("{nj_transit:#?}");
}