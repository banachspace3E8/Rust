//Shishir Khanal
//Dec 24, 2026
//References as function parameters
//Generic Lifetime<'a> - A future lifetime that can vary
//Lifetime annotation - piece of metadata that we provide to the borrow checker so that it can validate that refs are valid
//Lifetime Elision - omitting generic lifetime annotations in situations where the borrow checker can infer the lifetime relationships automatically 
//3 Elision Rules:
//  1. The compiler assigns a lifetime to each parameter that is a reference
//  2. If there is one reference parameter, the borrow checker will infer that their lifetimes are related
//  3. In a method def, if there are multiple ref params but one of them is self, borrow checker will assume the lifetime of the instance is connected to 
//     the lifetime of the return value
//connection is between the referent and return value
//Creates coupling between return reference and the original data source the items is referent to
fn select_first_two_elements<'a>(items: &'a [String])-> &'a [String]{
    &items[..2]
}

//Borrow checker is not sure what promise we are going to be making with the return value
// fn my_awesome_function<'0, '1>(second: &'0 String, value: &'1 i32) -> &'0 i32 {
//     value
// }

struct DentistAppointment{
    doctor: String,
}

//Third rule
impl DentistAppointment{
    fn book<'a, 'b, 'c>(&'a self, check_in_time: &'b str, check_out_time: &'c str) -> &'a str {
        println!("You ae booked from {check_in_time} to {check_out_time} with doctor {}", self.doctor);
        &self.doctor
    }
    //Violates Elision Rule3
    // fn book(&self, check_in_time: &str, check_out_time: &str) -> &str {
    //     println!("You ae booked from {check_in_time} to {check_out_time} with doctor {}", self.doctor);
    //     check_in_time
    // }
}

fn main(){
    let cities = vec![
        String::from("London"),
        String::from("New Jersey"),
        String::from("Barcelona")
        ];
    
    //generic ref connects cities value with the return type 
    //Hence preventing creation of ref to ref which gets cleaned up at the end of scope
    //Avoids turning into a dangling ref
    let two_cities = {
        let cities_reference = &cities;

        select_first_two_elements(cities_reference)

    };
    //drop(cities); //will cause compiler error
    println!("{two_cities:?}");
    {
        let coffees = [String::from("Latte"), String::from("Mocha")];
        let two_coffees = select_first_two_elements(&coffees);
        println!("{two_coffees:?}");
    }

    let appt = DentistAppointment{
        doctor: String::from("David"),
    };
    let result = appt.book("03:00PM","04:00");
    //drop(appt);
    println!("{result}");
}