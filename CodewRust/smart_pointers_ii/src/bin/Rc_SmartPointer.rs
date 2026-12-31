//Shishir Khanal
//Dec 31, 2026
//Rc smart pointer allows a data to have multiple owners

use std::rc::Rc;

#[derive(Debug)]
struct Employee{
    name: String
}

#[derive(Debug)]
struct Team{
    name: String,
    members: Vec<Rc<Employee>>
}


fn main(){
    let alice = Rc::new(Employee{
        name: String::from("Alice")
    });
    println!("Strong count: {}", Rc::strong_count(&alice));

    let engineering = Team{
        name: String::from("Engineering"),
        members: vec![Rc::clone(&alice)] //Not actually cloning under the hood, cloning the ownership
    };
    println!("Strong count: {}", Rc::strong_count(&alice));
    //println!("{:?}", alice); //doesnt allow

    {
        let design = Team{
                            name: String::from("Design"),
                            members: vec![Rc::clone(&alice)]
                            };
        println!("Strong count: {}", Rc::strong_count(&alice));
    }
    //Alice data has 3 owners: alice, engineering.members, design.members // count gets decremented once design goes out of scope
    println!("Strong count: {}", Rc::strong_count(&alice));

    println!("{:#?}", engineering.members);
    //println!("{:#?}", design.members);
}