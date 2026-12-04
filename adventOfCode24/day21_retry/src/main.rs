use std::fs;

fn expand_keypad(digit: &char) -> &str {
    "<vA"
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
