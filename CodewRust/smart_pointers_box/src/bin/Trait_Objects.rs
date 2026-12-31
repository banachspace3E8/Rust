//Shishir Khanal
//Dec 30, 2026
//Trait Object: Instance of some type that implements a specific trait
//Vector holding single type of object is faster
// dyn offers flexibility to store different objects

trait Wearable {
    fn wear(&self) -> String;
}

#[derive(Debug)]
struct Pants{
    fabric: String, 
    waist_size: u32
}

impl Wearable for Pants{
    fn wear(&self) -> String {
        format!("{} {} pants", self.waist_size, self.fabric)
    }
}

#[derive(Debug)]
struct Tie{
    color: String
}

impl Wearable for Tie {
    fn wear(&self) -> String {
        format!("{} tie", self.color)
    }
}

fn main () {
    let pants = Pants{
        fabric: "Cotton".to_string(),
        waist_size: 34 
    };

    let tie = Tie {
        color: "Red".to_string()
    };

    let outfit: Vec<Box<dyn Wearable>> = vec![Box::new(pants), Box::new(tie)];

    // for item in outfit{
    //     println!("Putting on the {}", item.wear());
    // }

    let items: Vec<String> = outfit.iter().map(|item| item.wear()).collect();
    println!("{items:#?}");
}