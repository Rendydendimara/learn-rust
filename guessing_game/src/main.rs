use rand::{Rng, rng};
use std::{cmp::Ordering, io};

fn main() {
    let mut secret_number = rng().random_range(1..=100);
    println!("Guessing the number!");

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(__) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");

                println!("Play again ? 1/0");

                let mut play_again = String::new();

                io::stdin()
                    .read_line(&mut play_again)
                    .expect("Failed to read line");

                let play_again: u32 = match play_again.trim().parse() {
                    Ok(num) => num,
                    Err(__) => continue,
                };

                if play_again == 1 {
                    secret_number = rng().random_range(1..=100);
                    continue;
                } else {
                    break;
                }
            }
        }
    }
}
