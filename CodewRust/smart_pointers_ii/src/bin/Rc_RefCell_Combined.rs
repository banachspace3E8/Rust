//Shishir Khanal
//Dec 31, 2026
// Combining Rc and RefCell to get both shared ownership and interior mutablility
//RefCell offers Runtime validation, no longer need a mutable variable
//Many-to-many relationships: Employee can be in many teams, any team can have many employees
//Reference Cycle problem: Engineering refs alice -> alice refs engineering
//Solution: Use weak ref (mutually shared refs) for employees -> team

use std::rc::{Rc, Weak};
use std::cell::RefCell;

#[derive(Debug)]
struct Employee{
    name: String,
    experience: u8,
     teams: Vec<Weak<Team>>
}

impl Employee{
    fn show_teams(&self){
        for weak_team in self.teams.iter() {
            if let Some(strong_team) = weak_team.upgrade(){
                println!("{} is on the {} team", self.name, strong_team.name);
            }; //Some(Rc)
        }
    }
}

impl Drop for Employee {
    fn drop(&mut self) {
        println!("Dropping Employee {}", self.name);
    }
}

#[derive(Debug)]
struct Team{
    name: String,
    members: Vec<Rc<RefCell<Employee>>> //Vector -> each element is ref to a smart pointer -> smart 
                                        //pointer is storing a RefCell that offers interior mutability of Employee struct
}

impl Drop for Team {
    fn drop(&mut self) {
        println!("Dropping team {}", self.name);
    }
}


fn main(){
    let alice = Rc::new(RefCell::new(Employee{
        name: String::from("Alice"),
        experience: 3,
        teams: vec![]
    }));

    let engineering = Rc::new(Team{
                                    name: String::from("Engineering"),
                                    members: vec![Rc::clone(&alice)]
                                });
    {
        let design = Rc::new(Team{
                            name: String::from("Design"),
                            members: vec![Rc::clone(&alice)]
                            });
        alice.borrow_mut().teams.push(Rc::downgrade(&design));
    }
    

    alice.borrow_mut().teams.push(Rc::downgrade(&engineering));//Circular relationship without weak pointer
    

    // println!("Alice strong count: {}", Rc::strong_count(&alice));
    // println!("Engineering strong count: {}", Rc::strong_count(&engineering));
    // println!("Engineering weak count: {}", Rc::weak_count(&engineering));
    // println!("Design strong count: {}", Rc::strong_count(&design)); //drop is not running, values arent being deallocated
    
    alice.borrow().show_teams();



}