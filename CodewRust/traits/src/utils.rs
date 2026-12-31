//Shishir Khanal
//Feb 3, 2026
//Utils module  

//use super::lodging::{Accomodation, Description};
use crate::lodging::{Accomodation, Description};

//entity can be any type as long as it implements the Accomodation trait
//we can envoke book and get_description methods on entity
//ENTITY IS AN IMMUTABLE REFERENCE(&impl ..) TO SOME TYPE THAT IMPLEMENTS THE ACCOMODATION TRAIT
//Mutable ref: &mut impl ..
//More Versatile
// fn book_for_one_night(entity: &mut impl Accomodation, guest: &str){
//     //println!("{}", entity.get_description());
//     entity.book(guest, 1);

// }
pub fn book_for_one_night<T: Accomodation + Description>(entity: &mut T, guest: &str){
    entity.book(guest, 1);

}

//Book two variables
// fn mix_and_match(first: &mut impl Accomodation, second: &mut impl Accomodation, guest: &str){
//     first.book(guest, 1);
//     second.book(guest, 1);
// }

// fn mix_and_match<T: Accomodation, U: Accomodation>(first: &mut T, second: &mut U, guest: &str){
//     first.book(guest, 1);
//     second.book(guest, 1);
// }

// fn mix_and_match(
//     first: &mut (impl Accomodation + Description), 
//     second: &mut impl Accomodation,  //Cant invoke get_description() on the second 
//     guest: &str)
//     {
//     first.book(guest, 1);
//     second.book(guest, 1);
// }

//Where clauses
pub fn mix_and_match<T, U>(
    first: &mut T, 
    second: &mut U,  //Cant invoke get_description() on the second 
    guest: &str
) where
    T:Accomodation + Description,
    U:Accomodation
    {
    first.book(guest, 1);
    second.book(guest, 1);
}
//returning two types using if else wont work!
// fn choose_best_place_to_stay() -> impl Accomodation + Description{
//     let likes_luxury = true;
//     if likes_luxury{
//         Hotel::new("The Luxe")
//     } else {
//         Hotel::new("Holiday Inn")
//     }
// }