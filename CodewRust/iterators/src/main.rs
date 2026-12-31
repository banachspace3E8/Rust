//Shishir Khanal
//Dec 25, 2026
//Iterators
//Imperative and declarative approaches
//Into iterator trait -> type promises that it can be converted into an into iterator, takes ownership away
//Iter method wont take ownership away, creates iterator of immutable refs

//use std::thread::current;
use std::collections::HashMap;

fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];
    //into iterator transfers ownership
    let mut my_iterator = numbers.into_iter();
    println!("{:?}", my_iterator);
    println!("{:?}", my_iterator.next());
    println!("{:?}", my_iterator);
    println!("{:?}", my_iterator.next());
    println!("{:?}", my_iterator);
    println!("{:?}", my_iterator.next());
    //Returns None after all elements are exhausted
    println!("{:?}", my_iterator);

    let my_vector = vec![false, true, false];
    let my_itr = my_vector.into_iter();

    let mut my_hashmap = HashMap::new();
    my_hashmap.insert("CBS", 2);
    let my_iterator = my_hashmap.into_iter();


    // for number in numbers {
    //     println!("{number}");
    // }

    // let mut current_index = 0;
    // let final_index = numbers.len() - 1;

    // while current_index <= final_index {
    //     println!("{}", numbers[current_index]);
    //     current_index += 1;
    // }


    // loop{
    //     if current_index > final_index{
    //         break;
    //     }
    //     println!("{}", numbers[current_index]);
    //     current_index += 1;
    // }
    let numbers = vec![4, 8, 15, 16, 23, 42];
    let mut my_itr = numbers.into_iter();
    // if we use numbers directly, for loop calls into iter behind the scenes
    // if you use &numbers it calls iter()
    for number in my_itr{
        println!("{number}");
    }
    // after loop we cant access my_itr and numbers have become invalid, they lost ownership of their value
    //println!("{my_itr}");

    let nums = vec![4, 8, 15, 16, 23, 42];
    let mut my_itr2 = nums.iter();
    // if we use numbers directly, for loop calls into iter behind the scenes
    for number in my_itr2{
        println!("{number}");
    }
    println!("{:?}", nums);
    //println!("{my_iter2}"); wont work
    let my_itr3 = nums.iter();
    for number in my_itr3{
        println!("{number}");
    }
    println!("{:?}", nums);

    let cities = vec![String::from("Phoenix"), String::from("Dallas")];

    for city in &cities{
        println!("{city}");
    }
    println!("{cities:?}");

}
