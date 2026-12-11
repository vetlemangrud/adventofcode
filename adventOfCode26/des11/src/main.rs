use std::{collections::HashSet, fs, hash::Hash, io::ErrorKind::NetworkDown};

use regex::Regex;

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

struct Greater(i64);
struct Less(i64);

fn part2(input: &str) {
    let conditional_re = Regex::new(r"if acc (.) (-?\d+)").unwrap();
    let add_re = Regex::new(r"acc = acc \+ (-?\d+)").unwrap();
    let sub_re = Regex::new(r"acc = (-?\d+) - acc").unwrap();
    let mut possible_acc: HashSet<i64> = HashSet::from([2026]);
    'line: for line in input.trim().lines().rev() {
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

fn main() {
    let input = fs::read_to_string("test_input").unwrap();
    part1(&input);
}
