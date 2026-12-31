//Shishir Khanal
//Dec 26, 2026
//flat_map()



fn main(){
    let attendees = [
        "Bob, Mary, Kevin",
        "Mike, Robbie, Matt, Austin",
        "Piers, Liam"
    ];

    let attendees = attendees
                                .iter()
                                .map(|group|{group.split(", ")})
                                .flatten()
                                .collect::<Vec<&str>>();
    println!("{attendees:?}");
    let attendees = attendees
                                .iter()
                                .flat_map(|group| group.split(", "))
                                .collect::<Vec<&str>>();
    println!("{attendees:?}");


}