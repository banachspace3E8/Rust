//Shishir Khanal
//Dec 25, 2026
//Hashmap iteration

use std::collections::HashMap;

fn main(){
    let mut todos = HashMap::new();
    todos.insert("Pick up groceries", false);
    todos.insert("Study Rust", true);
    todos.insert("Pick up groceries", false);
    todos.insert("Sleep", false);

    for (todo, completion_status) in & mut todos{
        println!("Task: {todo}, Complete: {completion_status}");
        *completion_status = true;
    }

    println!("{todos:?}");
}