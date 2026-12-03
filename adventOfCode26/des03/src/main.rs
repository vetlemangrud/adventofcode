use std::{collections::HashMap, fs};

fn part1(input: &str) {
    let lines = input.lines();
    let height = lines.clone().count() as i64;
    let width = lines.clone().next().unwrap().len() as i64;
    let mut map: HashMap<(i64, i64), bool> = HashMap::new();
    for (y, line) in lines.enumerate() {
        for (x, char) in line.chars().enumerate() {
            map.insert((x as i64, y as i64), char == '#');
        }
    }

    let mut squares = 0;
    for y in 0..height - 1 {
        for x in 0..width - 1 {
            let max_size = (height - y).min(width - x);
            'check: for size in 1..max_size {
                let corners = vec![(x, y), (x + size, y), (x, y + size), (x + size, y + size)];
                for corner in corners {
                    if !map.get(&corner).unwrap() {
                        continue 'check;
                    }
                }
                squares += 1;
            }
        }
    }
    dbg!(squares);
}

fn part2(input: &str) {
    let lines = input.lines();
    let height = lines.clone().count() as i64;
    let width = lines.clone().next().unwrap().len() as i64;
    let mut map: HashMap<(i64, i64), bool> = HashMap::new();
    for (y, line) in lines.enumerate() {
        for (x, char) in line.chars().enumerate() {
            map.insert((x as i64, y as i64), char == '#');
        }
    }

    let mut squares = 0;
    for y in 0..height - 1 {
        for x in 0..width - 1 {
            if !map.get(&(x, y)).unwrap() {
                continue;
            }
            for x_add in 1..width - x {
                'check: for y_add in 0..height - y {
                    let corners = vec![
                        (x, y),
                        (x + x_add, y + y_add),
                        (x + x_add - y_add, y + y_add + x_add),
                        (x - y_add, y + x_add),
                    ];
                    for corner in corners {
                        if !map.get(&corner).unwrap_or(&false) {
                            continue 'check;
                        }
                    }
                    squares += 1;
                }
            }
        }
    }
    dbg!(squares);
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    part1(&input);
    part2(&input);
}
