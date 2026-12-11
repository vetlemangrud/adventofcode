use std::{collections::HashSet, fs};

use regex::Regex;

use crate::Condition::{Greater, Smaller};

fn part1(input: &str) {
    let mut acc = 2026;
    let conditional_re = Regex::new(r"if acc (.) (-?\d+)").unwrap();
    let add_re = Regex::new(r"acc = acc \+ (-?\d+)").unwrap();
    let sub_re = Regex::new(r"acc = (-?\d+) - acc").unwrap();
    'line: for line in input.trim().lines() {
        match conditional_re.captures(line) {
            Some(capture) => {
                let conditional = capture.get(1).unwrap().as_str();
                let number: i64 = capture.get(2).unwrap().as_str().parse().unwrap();
                if conditional == ">" && acc <= number {
                    continue 'line;
                }
                if conditional == "<" && acc >= number {
                    continue 'line;
                }
            }
            None => (),
        }

        match add_re.captures(line) {
            Some(capture) => {
                let number: i64 = capture.get(1).unwrap().as_str().parse().unwrap();
                acc += number;
            }
            None => (),
        }
        match sub_re.captures(line) {
            Some(capture) => {
                let number: i64 = capture.get(1).unwrap().as_str().parse().unwrap();
                acc = number - acc;
            }
            None => (),
        }
    }
    dbg!(acc);
}

enum Condition {
    Greater(i64),
    Smaller(i64),
}
enum Operation {
    Add(i64),
    Sub(i64),
}
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

fn parse_instructions(input: &str) -> Vec<Instruction> {
    let conditional_re = Regex::new(r"if acc (.) (-?\d+)").unwrap();
    let add_re = Regex::new(r"acc = acc \+ (-?\d+)").unwrap();
    let sub_re = Regex::new(r"acc = (-?\d+) - acc").unwrap();
    let mut instructions = Vec::new();
    for line in input.trim().lines() {
        let operation: Operation = if add_re.is_match(line) {
            let captures = add_re.captures(line).unwrap();
            Operation::Add(captures.get(1).unwrap().as_str().parse().unwrap())
        } else {
            let captures = sub_re.captures(line).unwrap();
            Operation::Sub(captures.get(1).unwrap().as_str().parse().unwrap())
        };
        let condition = conditional_re.captures(line).map(|captures| {
            let num = captures.get(2).unwrap().as_str().parse().unwrap();
            match captures.get(1).unwrap().as_str() {
                ">" => Greater(num),
                "<" => Smaller(num),
                _ => panic!("Condition was not > or <"),
            }
        });
        instructions.push(Instruction {
            operation,
            condition,
        });
    }
    instructions
}

fn perform_inverse_operation(range: (i64, i64), operation: &Operation) -> (i64, i64) {
    match operation {
        Operation::Sub(num) => (num - range.1, num - range.0),
        Operation::Add(num) => (range.0 - num, range.1 - num),
    }
}

// Input a range and a condition. Left side of the output is the range that does not follow the
// condition
fn partition(
    range: (i64, i64),
    condition: &Option<Condition>,
) -> (Option<(i64, i64)>, Option<(i64, i64)>) {
    match condition {
        None => (None, Some(range)),
        Some(con) => match con {
            Greater(num) => {
                if range.1 <= *num {
                    (Some(range), None)
                } else if range.0 > *num {
                    (None, Some(range))
                } else {
                    (Some((range.0, *num)), Some((num + 1, range.1)))
                }
            }
            Smaller(num) => {
                if range.0 >= *num {
                    (Some(range), None)
                } else if range.1 < *num {
                    (None, Some(range))
                } else {
                    (Some((*num, range.1)), Some((range.0, num - 1)))
                }
            }
        },
    }
}

fn find_prev_ranges(range: (i64, i64), instuction: &Instruction) -> HashSet<(i64, i64)> {
    let mut out = HashSet::new();
    partition(range, &instuction.condition)
        .0
        .map(|r| out.insert(r));
    partition(
        perform_inverse_operation(range, &instuction.operation),
        &instuction.condition,
    )
    .1
    .map(|r| out.insert(r));
    out
}

fn part2(input: &str) {
    let instructions = parse_instructions(input);
    let mut ranges = HashSet::from([(2026, 2026)]);
    for instruction in instructions.iter().rev() {
        let mut joint_ranges = HashSet::new();
        let mut new_ranges: Vec<_> = ranges
            .iter()
            .flat_map(|range| find_prev_ranges(*range, instruction))
            .collect();
        new_ranges.sort_by_key(|(a, _)| *a);
        let mut next_range = *new_ranges.iter().next().unwrap();
        for range in new_ranges {
            if range.0 <= next_range.1 + 1 {
                next_range.1 = range.1.max(next_range.1);
            } else {
                joint_ranges.insert(next_range);
                next_range = range;
            }
        }
        joint_ranges.insert(next_range);
        ranges = joint_ranges;
    }
    dbg!(
        ranges
            .iter()
            .map(|range| range.1 - range.0 + 1)
            .sum::<i64>()
    );
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    //part1(&input);
    part2(&input);
}
