//Shishir Khanal
//Dec 29, 2026
//Linked List using Box

#[derive(Debug)]
enum LinkedList<T>{
    Empty,
    Node {value: T, next: Box<LinkedList<T>>}
}

fn main(){
    let list = LinkedList::Node { 
        value: 1.3, 
        next: Box::new(LinkedList::Node{
            value: 2.6,
            next: Box::new(LinkedList::Node { 
                value: 3.9, 
                next: Box::new(LinkedList::Empty)
            })
        })
    };
    println!("{list:#?}");

    let im_with_you = LinkedList::Node { 
        value: String::from("I'm with you"), 
        next: Box::new(LinkedList::Empty) };
    //println!("{im_with_you:#?}");
    
    let sk8er_boi = LinkedList::Node { 
        value: String::from("Sk8er boi"), 
        next: Box::new(im_with_you) };
    println!("{sk8er_boi:#?}");
}