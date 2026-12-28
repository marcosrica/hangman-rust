use std::io;

use crate::input_output::print_game_state;

mod word_picker;
mod input_output;

fn main() {
    let word: String = word_picker::get_word();
    let mut playing = true;

    let mut wrong_guesses: Vec<char> = Vec::new();
    let mut right_guesses: Vec<char> = Vec::new();

    while playing {
        println!();
        input_output::print_game_state(&word, &wrong_guesses, &right_guesses);

        let guess: char = input_output::get_user_guess().to_ascii_lowercase();

        if word.contains(guess) { right_guesses.push(guess); }
        else { wrong_guesses.push(guess); }

        if wrong_guesses.iter().count() > 5 {
            print_game_state(&word, &wrong_guesses, &right_guesses);
            println!("GAME OVER");
            playing = false;
        }
        else {
            playing = check_if_won(&word, &right_guesses);
            if !playing {
                println!("You guessed it!");
            }
        }
    }
    
    println!("The word was {}", word);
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