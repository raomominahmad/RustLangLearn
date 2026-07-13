#![allow(dead_code)]
use rand::Rng;
use std::io;

pub fn rand_num() {
    println!("Guess the number!");
    // Lazily initialized means: Don't create or initialize something until it is actually needed for the first time.
    // Just like Cofee machine in office stays off until someone presses the cofee button
    // provide random seed that will be provided by OS as seed value
    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("The secret number is: {secret_number}");

    println!("Please input your guess");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to readline");

    println!("You guessed: {guess}");
}
