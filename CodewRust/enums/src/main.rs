//Shishir Khanal
//Jan 2, 2026
//Enums in Rust
//Enum -> A type that represents a set of possible values. Each possible value is called a variant
//Enums do not implement debug or display trait
#[derive(Debug)]
enum CardSuit {
    Hearts,
    Diamonds,
    Spades,
    Clubs
}

struct Card{
    rank: String,
    suit: CardSuit
}

#[derive(Debug)]
struct Credentials{
    username: String,
    password: String
}

//Tuple Variants
//Behind the scenes, each enum variant becomes a function that constructs an instance of that enum variant and accepts those respective values
//Enum's memory allocation will be based on what the largest variant requires eg, a pointer to a string occupies 24 bytes on stack
#[derive(Debug)]
enum PaymentMethodType{
    CreditCard(String), // Tuple Variant
    DebitCard(String),
    //PayPal(String, String)  // at least 48 bytes
    PayPal(Credentials), // PayPal{username: String, password: String} //Diferent under the hood but accomplishes same purpose
    HeyPal {username: String, password: String}, //Struct Variant
    Cash // Unit Variant
}

#[derive(Debug)]
enum Beans {
    Pinto,
    Black
}

#[derive(Debug)]
enum Meat{
    Chicken,
    Steak
}

//Nesting enums
#[derive(Debug)]
enum RestaurantItem{
    //Burrito(Meat)
    //Bowl(Meat)
    Burrito{meat: Meat, beans: Beans},
    Bowl{meat: Meat, beans: Beans},
    VeganPlate
}

enum OperatingSystem{
    Windows,
    MacOS,
    Linux
}

fn years_since_release(os: OperatingSystem) -> u32{
    match os {
        OperatingSystem::Windows => {
            println!("quite an old os");
            39
        },
        OperatingSystem::MacOS => 23,
        OperatingSystem::Linux => 34
    }
}

enum LaundaryCycle{
    Cold,
    Hot{temperature: u32},
    Delicate(String)
}

impl LaundaryCycle{
    fn wash_laundry(&self){
        match self{
            LaundaryCycle::Cold => {
            println!("Running the laundary with cold temperature")
            },
            LaundaryCycle::Hot{temperature} => {
                println!("Running the laundary with a temperature of {temperature}")   
            },
            LaundaryCycle::Delicate(fabric_type) => {
                println!("Running the laundary with a delicate cycle for {fabric_type}")   
            }
        }
    }
}

// fn wash_laundary(cycle: LaundaryCycle){
//     match cycle {
//         LaundaryCycle::Cold => {
//             println!("Running the laundary with cold temperature")
//         },
//         LaundaryCycle::Hot{temperature} => {
//             println!("Running the laundary with a temperature of {temperature}")   
//         },
//         LaundaryCycle::Delicate(fabric_type) => {
//             println!("Running the laundary with a delicate cycle for {fabric_type}")   
//         }
//     }
// }

//Enums catching multiple values
#[derive(Debug)]
enum OnlineOrderStatus{
    Ordered,
    Packed,
    Shipped,
    Delivered
}

impl OnlineOrderStatus{
    fn check(&self) {
        match self{
            // OnlineOrderStatus::Ordered | OnlineOrderStatus::Packed => {
            //     println!("Your item is being prepped for shipment");
            // }
            OnlineOrderStatus::Delivered => {
                println!("Your item has been delivered");
            }
            // _ => {
            //     println!("Your item is not there yet");
            // }
            other_status => {
                println!("Your item is {other_status:?}");
            }
        }
    }
}

//Match with exact Value
enum Milk{
    Lowfat(i32),
    Whole,
    NonDiary {kind: String}
}

// impl Milk{
//     fn drink(self){
//         match self{
//             Milk::Lowfat(2) => {
//                 println!("Delicious, 2% milk is my favourite!");
//             }
//             Milk::Lowfat(percent) => {
//                 println!("You've got the lowfat {percent} percent version");
//             }
//             Milk::Whole => {
//                 println!("You've got the whole milk!");
//             }
//         }
//     }
// }

fn main() {
    let first_card = CardSuit::Hearts;
    let mut second_card = CardSuit::Spades;
    second_card = CardSuit::Clubs;

    println!("{:?}", second_card);

    let card_suits = [CardSuit::Hearts, CardSuit::Clubs];
    let card_suits = (CardSuit::Hearts, CardSuit::Spades);

    //Enums with Associated Values
    //let visa = (PaymentMethodType::CreditCard, String::from("0034-5678-1234-6789"));
    let visa = PaymentMethodType::CreditCard(String::from("0034-5678-1234-6789"));
    let mastercard = PaymentMethodType::CreditCard(String::from("0034-5678-1234-6789"));

    println!("{:?}", visa);
    println!("{:?}", mastercard);

    let mut my_payment_method = PaymentMethodType::CreditCard(String::from("0034-5678-1234-6789"));

    //my_payment_method = PaymentMethodType::PayPal(String::from("bob@job.com"), String::from("Password"));

    println!("{:?}", my_payment_method);

    //Struct Variant
    let paypal_credentials = Credentials{
        username: String::from("bob@gmail.com"),
        password: String::from("Password")
    };

    let paypal = PaymentMethodType::PayPal(paypal_credentials);
    println!("{:?}", paypal);

    let heypal = PaymentMethodType::HeyPal{
        username: String::from("bob@gmail.com"),
        password: String::from("Password")
    };
    println!("{:?}", heypal);
    
    //Nested Enums
    //let lunch = RestaurantItem::Burrito(Meat::Chicken);
    //let dinner = RestaurantItem::Bowl(Meat::Steak);
    let lunch = RestaurantItem::Burrito{
        meat: Meat::Steak,
        beans: Beans::Pinto
    };
    let dinner = RestaurantItem::Bowl{
        meat: Meat::Chicken,
        beans: Beans::Black
    };
    let abandoned_meal = RestaurantItem::VeganPlate;
    println!("Lunch was {lunch:?} and dinner was {dinner:?}");
    println!("Nobody ate {abandoned_meal:?}");


    //Match
    let my_computer = OperatingSystem::MacOS;
    let age = years_since_release(my_computer);
    println!("My computer's os is {age} years old");

    let my_dads_computer = OperatingSystem::Windows;
    let dads_computer_age = years_since_release(my_dads_computer);
    println!("My dads computer's os is {dads_computer_age} years old");

    // wash_laundary(LaundaryCycle::Cold);
    // wash_laundary(LaundaryCycle::Hot { temperature: 100 });
    // wash_laundary(LaundaryCycle::Delicate(String::from("Silk")));
    LaundaryCycle::Cold.wash_laundry();
    LaundaryCycle::Hot { temperature: 100 }.wash_laundry();
    LaundaryCycle::Delicate(String::from("Silk")).wash_laundry();

    //Catching multiple values
    OnlineOrderStatus::Delivered.check();
    OnlineOrderStatus::Shipped.check();

    //Match with exact value
    // Milk::Lowfat(1).drink();
    // Milk::Lowfat(2).drink();
    // Milk::Whole.drink();

    //if-let
    let my_beverage = Milk::Whole;

    if let Milk::Whole = my_beverage{
        println!("You have whole milk");
    }

    let my_beverage = Milk::Lowfat(2);
    if let Milk::Lowfat(percent) = my_beverage{
        //percent only exist within this block
        println!("Your beverage is {percent}% milk");
    }

    let my_beverage = Milk::NonDiary { kind: String::from("Oat")};
    if let Milk::NonDiary{kind} = my_beverage{
        //percent only exist within this block
        println!("Your beverage is {kind} milk");
    } else {
        println!("You have some other milk variant");
    }

    //Rust 1.65 and later -> let-else construct
    // let my_beverage = Milk::Whole;
    
    // //else executes if my_beverage != Lowfat variant
    // //if equal, we will be able to declare percent variable within the block and use after the block in the entire scope of function
    // let Milk::Lowfat(percent) = my_beverage else {
    //     println!("You do not have the low fat milk");
    //     return;
    // };
    // println!("{percent}% milk is available here");

    // let my_beverage = Milk::Lowfat(2);
    // let Milk::Lowfat(percent) = my_beverage else {
    //     println!("You so not have the low fat milk");
    //     return;
    // };
    // println!("{percent}% milk is available here");

    let my_beverage = Milk::NonDiary { kind: String::from("Oat") };
    let Milk::NonDiary {kind} = my_beverage else {
        println!("You so not have the non diary milk");
        return;
    };
    println!("{kind} milk is available here");

}
