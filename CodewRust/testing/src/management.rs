//What is a better way to inject dependency?
//If we have to decouple tests: venue management from movie theater, what can we do?


use crate::attractions::{MovieTheater, TicketSeller};

#[derive(Debug)]
// struct VenueManagement{
//     venue: MovieTheater,
//     manager: Option<String>
// }
pub struct VenueManagement<T: TicketSeller>{
    pub venue: T,
    pub manager: Option<String>
}

//Instantiating venuemanagement management we are instantiating Movie theater as well
impl<T: TicketSeller> VenueManagement<T>{
    pub fn new(venue: T) -> Self {
        Self {
            venue,
            manager: None
        }
    }

    fn hire_manager(&mut self, manager: &str){
        self.manager = Some(manager.to_string());
    }

    pub fn make_money(&mut self){
        self.venue.sell_ticket();
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    //use crate::attractions::MovieTheater;
    use pretty_assertions::assert_eq;

    struct DummyVenue {}

    impl TicketSeller for DummyVenue{

        fn sell_ticket(&mut self) {
            
        }
    }

    #[test]
    fn venue_management_can_hire_manager(){
        //let movietheater = MovieTheater::new();
       //let mut venue_mgmt = VenueManagement::new(movietheater);
       let dummy_venue = DummyVenue{};
       let mut venue_mgmt = VenueManagement::new(dummy_venue);
        venue_mgmt.hire_manager("Mario");
        assert_eq!(venue_mgmt.manager.unwrap(),String::from("Mario"));
    }
}