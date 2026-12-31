//Shishir Khanal
//Dec 26, 2026
//last(), nth(), nth_back()


fn main(){
    let performers = ["Rustful Five", "Rust in Peace", "Rustin Beiber"];

    let last = performers.into_iter().last().unwrap();
    println!("{last}");

    //nth
    let second = performers.into_iter().nth(1);
    println!("{second:?}");
    
    //Rust counts the indices from the back starting with 0 as well
    let second_to_last = performers.into_iter().nth_back(1).unwrap();
    println!("{second_to_last:?}");

    let target_index = performers.iter().position(|element| *element == "Rustin Beiber");
    println!("{target_index:?}");

    let target_index = performers.into_iter().position(|element| element == "Rustin Beiber");
    println!("{target_index:?}");
}