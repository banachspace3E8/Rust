//Shishir Khanal
//Dec 26, 2026
// copied() converts iterator from storing &T elements to T elements, makes a copy of T element
// T must implement copy trait

//Cloned method similarly converts an iterator from storing &T elements to T elements
//Makes a clone of each T element, T data must implement clone trait

fn main(){
    let teas = [
        String::from("Hot Earl Grey"),
        String::from("Iced Green"),
        String::from("Hot Matcha")
    ];

    //let more_teas = teas.iter().cloned().collect::<Vec<String>>();
    let more_teas = teas.clone().into_iter().collect::<Vec<String>>();
    //Take each ref string and make a copy of it
    let more_teas = teas.iter().map(|tea| tea.clone()).collect::<Vec<String>>();
    println!("{more_teas:?}");
    //filter first and then clone filtered list, more efficient
    let more_teas = teas
                    .iter()
                    .filter(|tea| tea.contains("Hot"))
                    .cloned()
                    .collect::<Vec<String>>();
    println!("{more_teas:?}");

    //Clone first and then filter, less efficient
    let more_teas = teas
                    .iter()
                    .cloned()
                    .filter(|tea| tea.contains("Hot"))
                    .collect::<Vec<String>>();
    println!("{more_teas:?}");
}