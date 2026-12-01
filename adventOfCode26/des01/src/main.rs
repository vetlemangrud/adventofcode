use std::{collections::HashMap, fs, str::Lines};

fn part1(lines: Lines) {
    let mut count: HashMap<u32, u32> = HashMap::new();
    for line in lines {
        let num: u32 = line.parse().unwrap();
        let existing = count.get(&num).unwrap_or(&0);
        count.insert(num, existing + 1);
    }
    let mut pairs: Vec<_> = count.iter().collect();
    pairs.sort_by_key(|(_, v)| *v);

    let sum: u32 = pairs
        .iter()
        .rev()
        .take(3)
        .map(|(k, _)| *k)
        .fold(1, |a, b| a * b);
    dbg!(sum);
}

fn part2(lines: Lines) {
    let mut count: HashMap<u32, u32> = HashMap::new();
    for line in lines {
        let num: u32 = line.parse().unwrap();
        let existing = count.get(&num).unwrap_or(&0);
        count.insert(num, existing + 1);
    }
    let mut pairs: Vec<_> = count.iter().collect();
    pairs.sort_by_key(|(_, v)| *v);

    let sum: u32 = pairs.iter().take(3).map(|(k, _)| *k).fold(1, |a, b| a * b);
    dbg!(sum);
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let lines = input.lines();
    part1(lines.clone());
    part2(lines);
}
