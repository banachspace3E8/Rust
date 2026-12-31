//Shishir Khanal
//Dec 26, 2026
//zip(): Combines two iterators based on having the same index positions


fn  main(){
    let first_names = ["Casey", "Robert", "Sam"];
    let last_names = ["Willey", "Smith", "Rustman"];

    for (firstname, lastname) in first_names.iter().zip(last_names){
        println!("{firstname} {lastname}");
    }

    let complete_name = first_names
                                    .iter()
                                    .zip(last_names)
                                    .map(|(first_name, last_name)|{ format!("{first_name} {last_name}")})
                                    .collect::<Vec<String>>();

    println!("{complete_name:?}")
}