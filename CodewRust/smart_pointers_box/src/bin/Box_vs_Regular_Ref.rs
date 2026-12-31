//Shishir Khanal
//Dec 30, 2026
//Box vs Regular Ref

#[derive(Debug)]
enum LinkedListUsingBox<T>{
    Empty,
    Node{
        value: T, 
        next: Box<LinkedListUsingBox<T>>
    },
}

// N1 referencing N2, lifetime of N2 should outlast that of N1 to avoid dangling reference
#[derive(Debug)]
enum LinkedListUsingReference<'a, T>{
    Empty,
    Node{
        value: T,
        next: &'a LinkedListUsingReference<'a, T>
    }
}

//Wont work
// fn create_list<'a>() -> LinkedListUsingReference<'a, i32> {
//     //second node becomes dangling reference at the end of function execution
//     let second_node = LinkedListUsingReference::Node { 
//         value: 2, 
//         next: &LinkedListUsingReference::Empty };
//     //first node cannot live without second node
//     let first_node = LinkedListUsingReference::Node { 
//         value: 2, 
//         next: &second_node};

//     first_node
// }

//first node takes ownership of second node
fn create_list() -> LinkedListUsingBox<i32> {
    let second_node = LinkedListUsingBox::Node { 
        value: 2, 
        next: Box::new(LinkedListUsingBox::Empty) };

    let first_node = LinkedListUsingBox::Node { 
        value: 2, 
        next: Box::new(second_node)};

    first_node
}

fn main(){
   let list = create_list(); 
    println!("{list:#?}");
}