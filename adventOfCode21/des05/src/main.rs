use std::{cmp::max, cmp::min, collections::HashMap, fs};

use regex::Regex;

fn part1(input: &str) {
    let reg = Regex::new(r"(\d+),(\d+) -> (\d+),(\d+)").unwrap();
    let lines = input.lines().map(|i| reg.captures(i).unwrap());
    let mut cells: HashMap<(usize, usize), u32> = HashMap::new();
    for line in lines {
        let start: (usize, usize) = (line[1].parse().unwrap(), line[2].parse().unwrap());
        let end: (usize, usize) = (line[3].parse().unwrap(), line[4].parse().unwrap());
        if start.0 != end.0 && start.1 != end.1 {
            continue;
        };
        let minX = min(start.0, end.0);
        let maxX = max(start.0, end.0);
        let minY = min(start.1, end.1);
        let maxY = max(start.1, end.1);
        for x in minX..=maxX {
            for y in minY..=maxY {
                let existing = cells.get(&(x, y)).unwrap_or(&0);
                cells.insert((x, y), *existing + 1);
            }
        }
    }
    dbg!(cells.values().filter(|c| **c > 1).count());
}

fn part2(input: &str) {
    let reg = Regex::new(r"(\d+),(\d+) -> (\d+),(\d+)").unwrap();
    let lines = input.lines().map(|i| reg.captures(i).unwrap());
    let mut cells: HashMap<(i32, i32), u32> = HashMap::new();
    for line in lines {
        let start: (i32, i32) = (line[1].parse().unwrap(), line[2].parse().unwrap());
        let end: (i32, i32) = (line[3].parse().unwrap(), line[4].parse().unwrap());
        let direction = (end.0 - start.0, end.1 - start.1);
        let normalized_direction = (
            direction.0.checked_div(direction.0.abs()).unwrap_or(0),
            direction.1.checked_div(direction.1.abs()).unwrap_or(0),
        );
        let mut current = (
            start.0 - normalized_direction.0,
            start.1 - normalized_direction.1,
        );
        loop {
            current = (
                current.0 + normalized_direction.0,
                current.1 + normalized_direction.1,
            );
            let existing = cells.get(&current).unwrap_or(&0);
            cells.insert(current, *existing + 1);
            if current == end {
                break;
            }
        }
    }
    for y in 0..10 {
        for x in 0..10 {
            let num = *cells.get(&(x, y)).unwrap_or(&0);
            let string = &num.to_string();
            print!("{}", if num > 0 { string } else { "." })
        }
        println!("")
    }
    dbg!(cells.values().filter(|c| **c > 1).count());
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    part1(&input);
    part2(&input); // 34200 too high
}
