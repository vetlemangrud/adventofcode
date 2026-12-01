use std::fs;

fn part1(input: &str) {
    let fishes = input.trim().split(",").map(|s| s.parse::<usize>().unwrap());
    let mut counts: Vec<u64> = vec![0, 0, 0, 0, 0, 0, 0, 0, 0];
    for fish in fishes {
        counts[fish] += 1;
    }
    for _ in 0..256 {
        let zeroes = counts[0];
        for i in 0..counts.len() - 1 {
            counts[i] = counts[i + 1]
        }
        counts[6] += zeroes;
        counts[8] = zeroes;
    }
    dbg!(counts.iter().map(|u| *u).sum::<u64>());
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    part1(&input);
}
