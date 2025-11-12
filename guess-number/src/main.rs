use std::io;
use std::io::Write;
use rand::prelude::*;

fn main() {
    let mut rng = rand::rng();
    let x: u8 = rng.random_range(..=100);
    println!("Guess a number between 0 and 100!");
    io::stdout().flush()
        .expect("Could not flush stdout");

    let handle = io::stdin();
    let mut buffer = String::new();
    let mut guess: u8;
    let mut tries = 0;
    loop {
        buffer.clear();
        handle.read_line(&mut buffer)
            .expect("Failed to read from stdin");

        println!("buffer: {}", buffer);
        guess = buffer.trim().parse::<u8>().expect("Not an integer");
        tries += 1;
        if guess == x {
            break;
        }
        if guess > x {
            println!("Too high");
        }
        if guess < x {
            println!("Too low");
        }
        println!("Wrong number!");
    }

    let ordinal = match tries%10 {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    };
    println!("Guessed on {}{} guess", tries, ordinal);
}
