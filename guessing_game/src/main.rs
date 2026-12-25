use std::io;
use std::cmp::Ordering;
use rand::Rng;
use colored::*; 

fn main() {
    println!("{}", "Guess the number!".green());

    let secret_number = rand::thread_rng().gen_range(1..=101);
    let mut attempts = 5;

    loop {
        println!("Please input your guess");

        let mut guess = String::new();
        
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse(){
            Ok(num) => num,
            Err(_) => continue,
        };

        attempts -= 1;
        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("{},attempts left {}", "Too small!".red(), attempts),
            Ordering::Greater => println!("{},attempts left {}", "Too big!".red(), attempts),
            Ordering::Equal => {
                println!("{} with {} attempts left", "You win!".green(), attempts);
                break;
            },
        }

        if attempts == 0{
            println!("{} {}", "You lose, the number was ".red(), secret_number);
            break;
        }
    }
}
