#![allow(dead_code)]
use std::io;
pub fn guess() {
    println!("Guess the number!");
    println!("Please input your guess.");

    // By defualt immutable variables
    let mut guess = String::new();
    // The handle doesn't contain the user's input.
    // It's just an object that knows how to communicate with the terminal's standard input.
    // like variables, references are immutable by default
    let bytes_read = io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    // read_line returns Result type which is enum that has two states 'Ok' and 'Err'
    // instance of Result has expect method

    println!("You guessed! {guess}");
    println!("Bytes read: {bytes_read}");

    let x = 5;
    let y = 10;

    println!("x = {x} and y + 2 = {}", y + 2);
}
