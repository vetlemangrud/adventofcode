use std::{collections::HashMap, fs};

fn get_keypad_coord(digit: &char) -> (i64, i64) {
    let keypad = vec!["789", "456", "123", "_0A"];
    let (y, row) = keypad
        .iter()
        .enumerate()
        .find(|(_, s)| s.contains(*digit))
        .unwrap();
    let (x, _) = row.char_indices().find(|(_, c)| c == digit).unwrap();
    (x as i64, y as i64)
}

fn expand_keypad(prev_digit: &char, digit: &char) -> String {
    "ret".to_string()
}

fn calc_comlexity(code: &str) -> i64 {
    0
}

fn main() {
    let input = fs::read_to_string("test_input").unwrap();
    for line in input.lines() {
        println!("Processing {}", line);
        let complexity = calc_comlexity(line);
        println!("{} complexity: {}", line, complexity);
    }
}
