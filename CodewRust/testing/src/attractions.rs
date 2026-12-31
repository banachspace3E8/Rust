//Shishir Khanal
//Dec 27, 2026
//Testing in Rust
//cargo test attractions::tests::museum_can_have_impressive_art_collection
//cargo test ticket (tests that have word ticket in their name)
//cargo test -- --show-output
//cargo test --lib (runs unit test)
//cargo test --test '*' (runs integration test)
//cargo test --doc (documentation test)
//cargo test -- --format terse (concise display of test results, green dot for every passing test)
//cargo test -- --format pretty (verbose display of test results)

//child functions will automatically be public
pub trait TicketSeller{
    fn sell_ticket(&mut self);
}



#[derive(Debug, Eq, PartialEq)]
pub struct Museum{
    pub paintings: Vec<String>,
    pub revenue: u32
}

impl Museum{
    const MAXIMUM_CAPACITY: usize = 3;
    
    /// Creates a new museum instance.
    /// 
    /// # Examples
    /// ```
    /// use testing::attractions::Museum;
    /// 
    /// let museum = Museum::new();
    /// let empty_vec: Vec<String> = Vec::new();
    /// assert_eq!(museum.paintings, empty_vec);
    /// assert_eq!(museum.revenue, 0);
    /// ```
    pub fn new() -> Self{
        Self { 
            paintings: vec![], 
            revenue: 0 
        }
    }

    ///Buys a painting for the museum
    /// 
    /// # Examples
    /// ```
    /// use testing::attractions::Museum;
    /// 
    /// let mut museum = Museum::new();
    /// museum.buy_painting("Mona Lisa");
    /// assert_eq!(museum.paintings, vec!["Mona Lisa".to_string()]);
    /// ```
    pub fn buy_painting(&mut self, painting: &str){
        if self.paintings.len() >= Self::MAXIMUM_CAPACITY{
            panic!("Museum doesnt have storage space for another painting");
        }
        self.paintings.push(painting.to_string());
    }

    fn has_impressive_collection(&self) -> bool{
        self.paintings.len() > 2
    }
}

impl TicketSeller for Museum{
        fn sell_ticket(&mut self){
            if self.has_impressive_collection(){
                self.revenue += 35;
            }else{
                self.revenue += 25;
            }
    }
}

#[derive(Debug)]
pub struct MovieTheater{
    pub movies: Vec<String>,
    pub sales: u32
}

impl MovieTheater{
    pub fn new() -> Self{
        Self{
            movies: vec![],
            sales: 0
        }
    }

    pub fn add_movie(&mut self, movie: &str){
        self.movies.push(movie.to_string());
    }
}

impl TicketSeller for MovieTheater{
    fn sell_ticket(&mut self){
        self.sales += 15;
    }
}


#[cfg(test)]
mod tests{
    use super::*;
    use pretty_assertions::assert_eq;

    // #[test]
    // fn print_success(){
    //     println!("Succes inside the function");
    //     assert!(true);
    // }

    // #[test]
    // fn print_failure(){
    //     println!("Failure inside the function");
    //     assert!(false);
    // }

    #[test]
    #[ignore]
    fn museum_sells_ticket_to_increase_revenue3() -> Result<(), String>{
        let mut museum = Museum::new();
        museum.sell_ticket();
        if museum.revenue == 25{
            Ok(())
        }else{
            Err(String::from("The revenue from selling 1 ticket did not match expectations"))
        }
    }

    //If the museum has more number of paintings, they can charge more for the ticket
    #[test]
    fn museum_with_impressive_art_collection_charges_more_for_admission(){
        let mut museum = Museum::new();
        museum.buy_painting("Mona Lisa");
        museum.buy_painting("Mona Pisa");
        museum.buy_painting("Mona Giza");

        museum.sell_ticket();

        assert_eq!(museum.revenue, 35);
    }

    #[test]
    fn museum_sells_ticket_to_increase_revenue(){
        let mut museum = Museum::new();//crate:: or super:: works
        museum.sell_ticket();
        assert_eq!(museum.revenue, 25, "The revenue from selling 1 ticket didn't match expectations.")
    }
    //assert equal
    #[test]
    fn museum_can_sell_multiple_tickets(){
        let mut museum = Museum::new();//crate:: or super:: works
        museum.sell_ticket();
        museum.sell_ticket();
        assert_eq!(museum.revenue, 50)//mistake on test side
    }

    #[test]
    fn museum_can_have_impressive_art_collection2() -> Result<(), String>{
        let mut museum = Museum::new();
        museum.buy_painting("Painting1");
        museum.buy_painting("Painting2");
        museum.buy_painting("Painting3");

        if museum.has_impressive_collection() {
            Ok(())
        }else{
            Err(String::from("The museum didnt have an impressive collection despite having more than 2 paintings."))
        }
    }

    //assert
    #[test]
    fn museum_can_have_impressive_art_collection(){
        let mut museum = Museum::new();
        museum.buy_painting("Painting1");
        museum.buy_painting("Painting2");
        museum.buy_painting("Painting3");
        assert!(museum.has_impressive_collection(), "The museum didnt have an impressive collection despite having more than 2 paintings.");
    }
    //assert not equal
    #[test]
    fn museum_sells_ticket_to_increase_revenue2(){
        let mut museum = Museum::new();//crate:: or super:: works
        museum.sell_ticket();
        assert_ne!(museum.revenue, 0)
    }
    #[test]
    fn new_museums_are_equal(){
        let mut museum1 = Museum::new();
        //museum1.sell_ticket();
        let museum2 = Museum::new();
        assert_eq!(museum1, museum2, "Two new museum instances were not found equal: {museum1:?} // {museum2:?}");
    }

    #[test]
    #[should_panic(expected = "storage space")]
    fn museum_prohibits_adding_painting_when_capacity_has_been_reached(){
        let mut museum = Museum::new();
        museum.buy_painting("Mona Lisa");
        museum.buy_painting("Girl with a Pearl Earring");
        museum.buy_painting("The Starry Night");
        museum.buy_painting("Water Lilies");
    }
}


