use std::io::{self, Write};

mod word_picker;

fn main() {
    let word: String = word_picker::get_word();
    let mut playing = true;
    
    let mut wrong_guesses: Vec<char> = Vec::new();
    let mut right_guesses: Vec<char> = Vec::new();
    
    while playing {
        println!();
        print_game_state(&word, &wrong_guesses, &right_guesses);

        let guess: char = get_user_guess().to_ascii_lowercase();
        
        if word.contains(guess) { right_guesses.push(guess); }
        else { wrong_guesses.push(guess); }
        
        playing = check_if_won(&word, &right_guesses);
    }
    
    println!("You guessed it!");
    println!("The word was {}", word);
}


fn get_user_guess() -> char {
    let mut input = String::new();
    let mut guess_was_fine: bool = false;
    let mut final_guess: char = ' ';

    while !guess_was_fine {
        print!("Input your guess: ");
        io::stdout().flush().expect("Failed to print text");

        input.clear();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        let cleaned_input: &str = input.trim();

        if cleaned_input.chars().count() != 1 {
            println!("Error: invalid number of characters!");
            println!("You shall only gess characters one at a time");
        }
        else {
            final_guess = cleaned_input.chars().next().expect("Error while extracting input.");
            
            guess_was_fine = final_guess.is_alphabetic();
        }
    }

    return final_guess;
}

fn print_game_state(word: &String, wrong_guesses: &Vec<char>, right_guesses: &Vec<char>) {
    print!("Your wrong guesses: ");
    for c in wrong_guesses {
        print!("{}, ", c);
    }
    
    println!();
    print!("Your word so far is: ");
    for c in word.chars() {
        if right_guesses.contains(&c) {
            print!("{}", c);
        }
        else {
            print!("_");
        }
    }
    
    println!();
}

fn check_if_won(word: &String, right_guesses: &Vec<char>) -> bool {
    let mut failed = false;
    for c in word.chars() {
        if !right_guesses.contains(&c) {
            failed = true;
        }
    }
    
    return failed;
}