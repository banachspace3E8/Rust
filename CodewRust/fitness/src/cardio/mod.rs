//Shishir Khanal
//Jan 10, 2025
//Cardio module

const PERSONAL_TRAINER: &str = "Carl Cardio";

pub fn ask_about_program(){
    println!("The cardio trainer is {PERSONAL_TRAINER}");
}

#[derive(Debug)]
pub enum CardioTool{
    Treadmill,
    Bike
}

#[derive(Debug)]
pub struct Exercise{
    pub day: String,
    pub tool: CardioTool,
    pub minutes: u32
}

impl Exercise{
    fn new(day: String, tool: CardioTool, minutes: u32) -> Self{
        Self{
            day,
            tool,
            minutes
        }

    }
}