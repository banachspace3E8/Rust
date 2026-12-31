/* 
To compile the code:
1. In the terminal, the /src directory run:
    'rustc main.rs'
2. Then run './main' to see the output
*/

fn main() {
    let s = "My name is Shishir Khanal.\n\
    I am a human being\n\
    I am learning Rust programming language.";
    //If I use print, the terminal starts at the end of the current text
    println!("My multiline text is:\n{}", s);
}
