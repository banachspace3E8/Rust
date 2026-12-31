//Shishir Khanal
//Dec 31, 2026
//Advanced Smart Pointers: Cell, RefCell, LazyCell, OneCell, RC
//Interior Mutability: Ability to change whats inside of a value
//                     Design pattern where a value can mutate its internal state even when accessed through an immutable reference
//Cell: Allows partial data elements multable while keeping rest immutable, liumited to types that implement copy trait
//RefCell is useful when you are sure your code follows the borrowing rules but the compiler is unable to understand or guarentee that
//RefCell internally keeps track of number of mutable borrows being made and panics at runtime if there are more than 1, multiple immutable borrows is fine

//use std::cell::Cell;
use std::cell::RefCell;

// #[derive(Debug)]
// struct ConcertTicket{
//     section: String,
//     seat: String,
//     scanned: Cell<bool>
// }

#[derive(Debug)]
struct ConcertTicket{
    section: String,
    seat: String,
    scanned: bool
}

impl ConcertTicket{
    fn new(section: String, seat: String) -> Self {
        Self {
            section,
            seat,
            //scanned: Cell::new(false)
            scanned: false
        }
    }

    // fn admit_attendee(&self){
    //     self.scanned.set(true);
    // }
}

fn main() {
    // let ticket = ConcertTicket::new(
    //     String::from("A"),
    //     String::from("3")
    // );
    // println!("{}",ticket.scanned.get());
    // ticket.admit_attendee();
    // println!("{}",ticket.scanned.get());

    let ticket = RefCell::new(
                                            ConcertTicket::new(
                                                String::from("A"),
                                                String::from("3")
                                        ));
    println!("{:#?}",ticket);

    // let mut my_borrow = ticket.borrow_mut();
    // my_borrow.scanned = true;
    // drop(my_borrow);
    ticket.borrow_mut().scanned = true;
    println!("{:#?}", ticket);
    
    {
        let mut one = ticket.borrow_mut();
        one.seat = String::from('D');
        ticket.borrow_mut().seat = String::from("D");

    }

    
    println!("{}", ticket.borrow().seat);

    ticket.borrow_mut().seat = String::from("K");
    println!("{}", ticket.borrow().seat);
}
