use std::fs;
fn part1(input: &str) {
    let pattern: Vec<_> = "roygbv".chars().collect();
    let mut current = 'r';
    let mut len = 0;
    for char in input.trim().chars() {
        let curr = pattern.iter().position(|c| *c == current).unwrap();
        let next = pattern.iter().position(|c| *c == char).unwrap();
        if curr < next {
            len += next - curr;
        } else {
            len += pattern.len() + next - curr;
        }
        current = char;
    }
    dbg!(len);
}
fn part2(input: &str) {
    let pattern: Vec<_> = "roygbv".chars().collect();
    let sort_pattern: Vec<_> = "rvbgyo".chars().collect();
    let mut sorted_input: Vec<_> = input.trim().chars().collect();
    sorted_input.sort_by_key(|c| sort_pattern.iter().position(|ch| ch == c).unwrap());
    dbg!(&sorted_input);
    let mut current = 'r';
    let mut len = 0;
    for char in sorted_input {
        let curr = pattern.iter().position(|c| *c == current).unwrap();
        let next = pattern.iter().position(|c| *c == char).unwrap();
        if curr < next {
            len += next - curr;
        } else {
            len += pattern.len() + next - curr;
        }
        current = char;
    }
    dbg!(len);
}
fn main() {
    let input = fs::read_to_string("input").unwrap();
    part1(&input);
    part2(&input);
}
