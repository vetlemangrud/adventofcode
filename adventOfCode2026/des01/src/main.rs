use std::{fs, str::Lines};

fn part1(lines: Lines) {
    for line in lines {
        println!("{}", line)
    }
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let lines = input.lines();
    part1(lines);
}
