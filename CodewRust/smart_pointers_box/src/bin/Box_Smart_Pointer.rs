//Shishir Khanal
//Dec 29, 2026
//Box: Owned type that is a container around the raw pointer that holds the memory address of allocated heap data


fn main(){
    let my_box = Box::new(100);
    println!("{}", *my_box);

    //rules of ownership apply
    let your_box = my_box;
    println!("{your_box}")
}