//Shishir Khanal
//Jan 10, 2025
//Library Crate 

pub mod cardio;
pub mod weightlifting;
pub mod diet{
    const NUTRITIONIST: &str = "Norah Nutrition";

    pub fn ask_about_program(){
        println!("The nutritionist is {NUTRITIONIST}");
    }
}

pub use cardio::{self as CARDIO, CardioTool, Exercise as CardioExercise};
pub use weightlifting::{self as WEIGHTLIFTING, Exercise as WeightliftingExercise};

#[derive(Debug)]
pub struct GymWorkout{
    pub cardio: CardioExercise,
    pub weightlifting: WeightliftingExercise
}

impl GymWorkout{
    pub fn new(cardio: CardioExercise, weightlifting: WeightliftingExercise) -> Self{
        CARDIO::ask_about_program();
        WEIGHTLIFTING::ask_about_program();
        diet::ask_about_program();
        Self { cardio, weightlifting }
    }
}
