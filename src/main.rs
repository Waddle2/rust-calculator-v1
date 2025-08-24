use std::io::{self};

fn main() {
    
    println!("enter the two number you want to multiply");

println!("  number 1");
    let mut input1 = String::new();
    let mut input2 = String::new();

    io::stdin()
        .read_line(&mut input1)
        .expect("faild to read input");
    println!("  number two"); // dev build

    io::stdin()
        .read_line(&mut input2)
        .expect("faild to read input");

    let a: i32 = input1.trim().parse().expect("");
    let b: i32 = input2.trim().parse().expect("");

    println!("multiplying {}, by {}  ", a, b);
    //println!(" So yeah {}, and {} into integers ", a, b); // dev build
 
 multiply(a, b);

  println!("\nPress Enter to exit...");
    let mut pause = String::new();
    io::stdin().read_line(&mut pause).unwrap(); // waits for enter
    
    
}

fn multiply(value1: i32 , value2: i32) {
    print!("Result {}", value1 * value2);
    
}
