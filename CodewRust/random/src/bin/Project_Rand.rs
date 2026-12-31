//Shishir Khanal
//Dec 28, 2026
//Rand project in Rust

 /*
Let's model a card deck!
 
Begin by defining a `Suit` enum with the 4 possible suits: Clubs, Spades, Hearts, and Diamonds. Derive
the Copy, Clone, and Debug traits.
 
Define a `Rank` enum with the following ranks: Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten,
Jack, Queen, King, Ace, and Joker. Derive the Copy, Clone, and Debug traits.
 
Define a `Card` struct with a `rank` field set to a Rank and a `suit` field set to an Option<Suit>. The
reason we'll use Option here is because the Joker rank does not technically have a suit. Its `suit` will be
the None variant. Derive the Debug trait.
 
Define a `Deck` struct with a single `cards` field set to a vector of `Card` structs. Derive the Debug trait.
 
Define a `new` constructor function on the `Deck`. It should iterate over the 4 possible suits and the
13 main ranks (exclude Joker), create 52 Card instances, populate them into a  vector, and then instantiate and
return a `Deck` instance with the cards.
 
Define a `shuffle` method on `Deck` that randomizes the order of the cards. In `main`, instantiate the `Deck`,
call the method, and confirm the card order is randomized.
 
Define a `insert_jokers` method on `Deck`. It should insert 2 Joker cards into the deck at two random index
positions. As a reminder, a Joker will have a None suit. Invoke the method in `main` and confirm you see the
Jokers added.
 
Define a `delete_random_card` method on `Deck`. The deletion will be based on probability. The method should
have a 65% chance of deleting a random card from the `Deck`.  Target the deleted card by a random index
position.
 
In `main`, invoke the `delete_random_card` method 10 times (HINT: Don't write the method out 10 times.
Find a more creative way to repeat the action). Print out the length of `cards` vector after the operation.
We should expect to see the length decrease.
*/

use rand::{rng, Rng, seq::SliceRandom};
#[derive(Debug, Copy, Clone)]
enum Suit {
    Clubs,
    Spades,
    Hearts,
    Diamonds
}

#[derive(Debug, Copy, Clone)]
enum Rank{
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
    Joker
}

//Jocker suit -> None
#[derive(Debug)]
struct Card{
    rank: Rank,
    suit: Option<Suit>
}


#[derive(Debug)]
struct Deck{
    cards: Vec<Card>
}

impl Deck{
    fn new() -> Self{
        let suites = [Suit::Clubs, Suit::Spades, Suit::Hearts, Suit::Diamonds ];
        let ranks = [Rank::Two, 
                    Rank::Three, 
                    Rank::Four, 
                    Rank::Five, 
                    Rank::Six, 
                    Rank::Seven, 
                    Rank::Eight, 
                    Rank::Nine, 
                    Rank::Ten, 
                    Rank::Jack, 
                    Rank::Queen, 
                    Rank::King, 
                    Rank::Ace];
        let mut cards = Vec::with_capacity(52);

        for rnk in ranks.iter(){
            for sut in suites.iter(){
                cards.push(Card{
                        rank: *rnk, 
                        suit: Some(*sut)
                });
            }
        }
        Self{
            cards
        }
    }

    fn shuffle(&mut self){
        let mut my_rng = rng();
        self.cards.shuffle(&mut my_rng);
    }

    fn insert_jockers(&mut self){
        let mut my_rng = rng();
        for _ in 0..2{
            let random_index = my_rng.random_range(0..self.cards.len());
            let joker_card = Card{
                            rank: Rank::Joker,
                            suit: None
                            };
            self.cards.insert(random_index, joker_card);
        }
    }

    fn delete_random_card(&mut self){
        let mut my_rng = rng();
        let should_delete_card = my_rng.random_bool(0.65);
        if should_delete_card{
            let random_index = my_rng.random_range(0..self.cards.len());
            self.cards.remove(random_index);
        }
        
    }
}

fn main(){
    let mut deck = Deck::new();
    deck.shuffle();
    deck.insert_jockers();
    println!("{:#?}", deck);
    for _ in 0..10{
        deck.delete_random_card();
    }
    
    println!("{:#?}", deck.cards.len());
}