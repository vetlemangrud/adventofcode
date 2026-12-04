use std::fs;

use itertools::Itertools;

fn part1(input: &str) {
    let mut total = 0;
    let lines = input.trim().lines();
    for line in lines {
        let chars = line.chars();
        'len: for instr_len in 1..=line.len() {
            for i in 0..instr_len {
                let equal = chars
                    .clone()
                    .skip(i)
                    .step_by(instr_len)
                    .filter(|c| *c != '?')
                    .all_equal();
                if !equal {
                    continue 'len;
                }
            }
            total += instr_len;
            break 'len;
        }
    }
    dbg!(total); // not 37150, 7145
}

fn part2(input: &str) {
    part1(&input.replace("\n", ""));
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    part1(&input);
    part2(&input);
}
