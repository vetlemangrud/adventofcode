use std::{
    collections::{HashMap, HashSet},
    fs,
};

fn part1(input: &str) {
    let mut neighbors: HashSet<(u64, u64)> = HashSet::new();
    let mut ids: HashSet<u64> = HashSet::new();
    for line in input.trim().lines() {
        let first_light = line.split("-").next().unwrap().parse::<u64>().unwrap();
        for second_light in line
            .split("-")
            .skip(1)
            .flat_map(|l| l.split(",").map(|x| x.parse::<u64>().unwrap()))
        {
            if second_light == first_light {
                continue;
            };
            neighbors.insert((first_light, second_light));
            neighbors.insert((second_light, first_light));
            ids.insert(first_light);
            ids.insert(second_light);
        }
    }
    let mut seen: Vec<u64> = Vec::new();
    let mut frontier: HashSet<_> = ids
        .iter()
        .filter(|id| neighbors.iter().filter(|(a, _)| *id == a).count() != 4)
        .map(|id| *id)
        .collect();
    loop {
        seen.extend(frontier.iter());
        let next_frontier: HashSet<u64> = frontier
            .into_iter()
            .flat_map(|f| neighbors.iter().filter(|(a, _)| *a == f).map(|(_, b)| *b))
            .collect();
    }
}
fn main() {
    let input = fs::read_to_string("test_input").unwrap();
    part1(&input);
}
