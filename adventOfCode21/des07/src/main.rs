use std::fs;

fn part1(input: &str) {
    let crabs: Vec<i64> = input
        .trim()
        .split(",")
        .map(|s| s.parse().unwrap())
        .collect();
    let mut best_cost = i64::MAX;
    for i in 0..*crabs.iter().max().unwrap() {
        let cost: i64 = crabs.iter().map(|c| (c - i).abs()).sum();
        if cost < best_cost {
            best_cost = cost;
        }
    }
    dbg!(best_cost);
}

fn fuel_cost(travel: i64) -> i64 {
    let len = travel.abs();
    (len * (len + 1)) / 2
}

fn part2(input: &str) {
    let crabs: Vec<i64> = input
        .trim()
        .split(",")
        .map(|s| s.parse().unwrap())
        .collect();
    let mut best_cost = i64::MAX;
    for i in 0..*crabs.iter().max().unwrap() {
        let cost: i64 = crabs.iter().map(|c| (c - i).abs()).map(fuel_cost).sum();
        if cost < best_cost {
            best_cost = cost;
            dbg!(i);
        }
    }
    dbg!(best_cost);
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    part1(&input);
    part2(&input); //105084264 is too low, 213404927 too high
}
