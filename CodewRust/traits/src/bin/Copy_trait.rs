//Shishir Khanal
//Dec 21, 2026
//Copy trait - Subtrait of clone trait
//Obligated to implement Clone supertrait and its method

#[derive(Debug, Clone)]
struct Duration{
    hours: u32,
    minutes: u32,
    seconds: u32
}

impl Duration{
    fn new(hours: u32, minutes:u32, seconds: u32)-> Self{
        Self { hours, 
            minutes, 
            seconds 
        }
    }
}

impl Copy for Duration{}


fn main(){
    let one_hour = Duration::new(1,0, 0);
    let another_hour = one_hour;
    //println!("{:?}", one_hour); doesnt work without copy trait implementation, one hour is no longer the owner
    println!("{:?}", one_hour);
}