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
            .iter()
            .flat_map(|f| neighbors.iter().filter(|(a, _)| *a == *f).map(|(_, b)| *b))
            .filter(|id| !seen.contains(id))
            .collect();
        frontier = next_frontier;
        if frontier.len() == 0 {
            break;
        }
    }
    dbg!(seen.last().unwrap());
}

fn part2(input: &str, calibration_coords: ((i64, i64), (i64, i64), (i64, i64)), goal_id: u64) {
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
    let corners: HashSet<_> = ids
        .iter()
        .filter(|id| neighbors.iter().filter(|(a, _)| a == *id).count() == 2)
        .collect();

    let first_corner = **corners.iter().next().unwrap();
    let mut lights = vec![first_corner];

    let mut coords: HashMap<u64, (i64, i64)> = HashMap::new();
    if first_corner <= 3 {
        coords.insert(first_corner, (0, 0));
    }

    // First row
    loop {
        let next_id = *neighbors
            .iter()
            .filter(|(a, _)| a == lights.last().unwrap())
            .filter(|(_, b)| neighbors.iter().filter(|(a, _)| a == b).count() < 4)
            .map(|(_, b)| b)
            .filter(|id| !lights.contains(id))
            .next()
            .unwrap();
        if next_id <= 3 || next_id == 2026 {
            coords.insert(next_id, (lights.len() as i64, 0));
        }
        lights.push(next_id);
        if corners.contains(&next_id) {
            break;
        }
    }
    let size = lights.len();
    // Whole grid
    loop {
        let prev_light = lights.iter().rev().skip(size - 1).next().unwrap();
        let next_id = neighbors
            .iter()
            .filter(|(a, _)| a == prev_light)
            .map(|(_, b)| *b)
            .filter(|id| !lights.contains(id))
            .next()
            .unwrap();
        if next_id <= 3 || next_id == goal_id {
            coords.insert(
                next_id,
                (
                    (lights.len() as i64) % (size as i64),
                    (lights.len() as i64) / (size as i64),
                ),
            );
        }
        lights.push(next_id);
        if lights.len() == size * size {
            break;
        }
    }

    // I am not very proud of this, but based on the way I have built the grid, it has a random
    // orientation each run (including that it flips a random way). Instead of trying to fix the
    // orientation, I therefore just output the answer if the orientation happens to be correct
    // (should be about 1/8 of the time). If I get no answer, I just rerun the program.

    let translate_x = calibration_coords.0.0 - coords.get(&1).unwrap().0;
    let translate_y = calibration_coords.0.1 - coords.get(&1).unwrap().1;
    let translated_coords: HashMap<u64, (i64, i64)> = coords
        .iter()
        .map(|(id, (x, y))| (*id, (x + translate_x, y + translate_y)))
        .collect();

    if *translated_coords.get(&2).unwrap() == calibration_coords.1
        && *translated_coords.get(&3).unwrap() == calibration_coords.2
    {
        dbg!(*translated_coords.get(&goal_id).unwrap());
    }
}
fn main() {
    let input = fs::read_to_string("input").unwrap();
    //part1(&input);
    part2(&input, ((47, 30), (29, 59), (56, 35)), 2026);
}
