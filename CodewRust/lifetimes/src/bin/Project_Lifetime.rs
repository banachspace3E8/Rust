//Shishir Khanal
//Dec 24, 2026
//Project Lifetime

/*
Define a 'double_the_length' function that accepts a reference to a vector and returns a usize. The function
should be able to accept a reference to a vector storing any data type.
 
Return the length of the vector (you can acquire this with the 'len' method) times 2. The function accepts a
reference parameter.
 
Examples:
double_the_length(&vec![1, 2, 3]))    => 6
double_the_length(&vec![1, 2, 3, 4])) => 8
 
Does this function need lifetime annotations? Explain why or why not.
 
---
 
Define a `last_two` function that accepts a slice as a parameter. This function will eventually be invoked
with a &Vec<T>, but we want to use deref coercion to accept it as a slice. Return a slice as well.
 
The function should return a slice with the last two elements of the input.
 
Examples:
last_two(&vec![1, 2, 3])           => [2, 3]
last_two(&vec![1, 2, 3, 4, 5, 6])  => [5, 6]
 
Does this function need lifetime annotations? Explain why or why not.
 
---
 
Define a 'first_five' function that accepts two string slice parameters: 'text' and 'announcement'. The function
should print the value of 'announcement' and return a slice of the first 5 bytes of 'text'.
 
Example:
first_five("refrigerator", "Hello") => "refri"
 
Does this function need lifetime annotations? Explain why or why not.
 
--
 
Define a `find_string_that_has_content` function that accepts three string slice parameters: `first`,
`second`, and `target`.
 
Either the first or second string will hold the `target` substring. Return the string that contains the `target`
content. You can use the `contains` method on a string to check if holds a substring.
 
Example:
find_string_that_has_content("programming", "dining", "gram")
=> "programming"
 
Does this function need lifetime annotations?
Explain why or why not.
*/

//We accept single reference and outputing a separate new datatype
//We dont need lifetime annotation
fn double_the_length<T>(vec: &Vec<T>) -> usize{
    vec.len() * 2
} 

//Borrow checker has everything it needs to associate the refs
fn last_two<T>(input: &[T]) -> &[T]{
    &input[input.len()-2..]
}

//needs liffetime annotation
fn first_five<'a>(text: &'a str, announcement: &str) -> &'a str{
    println!("{announcement}");
    &text[..5]
}

//Needs lifetime annotation to specify the reference input and output share same lifetime
fn find_string_that_has_content<'a>(first: &'a str, second: &'a str, target: &'a str) -> &'a str{
    if first.contains(target) {
        first
    } else {
        second
    }
}

fn main(){
    let length1 = double_the_length(&vec![1, 2, 3]);
    let length2 = double_the_length(&vec![1, 2, 3, 4]);
    println!("{length1}");
    println!("{length2}");
    //Lifetime specification not needed because only one input and only one output so compiler automatically assigns the lifetime
    let num1 = vec![1, 2, 3];
    let num2 = vec![1, 2, 3, 4, 5, 6];
    let vec1 = last_two(&num1);
    let vec2 = last_two(&num2);
    println!("{vec1:?}");
    println!("{vec2:?}");

    println!("{:?}", first_five("refrigerator", "Hello"));

    println!("{:?}",find_string_that_has_content("programming", "dining", "gram"));
}