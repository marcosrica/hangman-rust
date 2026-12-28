use rand::seq::IndexedRandom;

pub fn get_word() -> String {
    let possible_words: Vec<String> = vec![String::from("hangman"), String::from("lylipad"), String::from("wordle"), String::from("truck")];
    let mut rng = rand::rng();
    
    let val = possible_words.choose(&mut rng);
    match val {
        Some(value) => String::from(value),
        None => return String::from("canoe"),
    }
} 