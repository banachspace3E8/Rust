//Shishir Khanal
//Dec 26, 2026
//flatten()


fn main(){
    let spreadsheet = vec![
        [1, 2, 3],
        [4, 5, 6],
        [7, 8, 9]
    ];

    let values = spreadsheet.into_iter().flatten().collect::<Vec<i32>>();
    println!("{values:?}");

}