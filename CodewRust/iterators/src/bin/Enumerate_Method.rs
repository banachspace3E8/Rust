//Shishir Khanal
//Dec 26, 2026
//enumerate: Adapter transforms an iterator so that it yields the index position along with the current element


fn main(){
    let applicants  = vec!["Rob", "Bob", "Cob", "Alex", "Piers", "John", "Dan"];

    //Every third person is going to be the winner
    let winner = applicants
                                    .iter()
                                    .enumerate()
                                    .filter(|(index, _)| index % 3 == 0)
                                    .map(|(_, applicant)| applicant )
                                    .collect::<Vec<&&str>>();
    println!("{winner:?}");

    let winner = applicants
                                    .into_iter()
                                    .enumerate()
                                    .filter_map(|(index, applicant)| 
                                    if index % 3 == 0{
                                        Some(applicant)
                                    }else{
                                        None
                                    })
                                    .collect::<Vec<&str>>();

    println!("{winner:?}");
}