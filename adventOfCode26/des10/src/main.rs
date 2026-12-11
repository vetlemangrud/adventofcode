use std::{collections::HashSet, fs};
struct Region {
    walls: HashSet<(i64, i64)>,
    robots: Vec<(i64, i64)>,
    shelters: Vec<(i64, i64)>,
}

fn possible_next_states_part_1(
    walls: &HashSet<(i64, i64)>,
    robots: &Vec<(i64, i64)>,
) -> HashSet<Vec<(i64, i64)>> {
    let directions: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    let mut next_states = HashSet::new();
    for (i, robot) in robots.iter().enumerate() {
        for dir in directions {
            let mut new_state = robots.clone();
            let new_pos = (robot.0 + dir.0, robot.1 + dir.1);
            if walls.contains(&new_pos) || robots.contains(&new_pos) {
                continue;
            }
            new_state[i] = new_pos;
            next_states.insert(new_state);
        }
    }
    next_states
}

fn possible_next_states_part_2(
    walls: &HashSet<(i64, i64)>,
    robots: &Vec<(i64, i64)>,
) -> HashSet<Vec<(i64, i64)>> {
    let directions = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    let mut next_states = HashSet::new();
    for dir in directions {
        let next_state: Vec<_> = robots
            .iter()
            .map(|robot| {
                let new_pos = (robot.0 + dir.0, robot.1 + dir.1);

                if walls.contains(&new_pos) || robots.contains(&new_pos) {
                    *robot
                } else {
                    new_pos
                }
            })
            .collect();
        next_states.insert(next_state);
    }
    next_states
}

fn is_goal_state(robots: &Vec<(i64, i64)>, shelters: &Vec<(i64, i64)>) -> bool {
    robots.iter().all(|robot| shelters.contains(robot))
}

fn parse_input(region_input: &str) -> Region {
    let mut walls = HashSet::new();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (y, line) in region_input.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            let pos = (x as i64, y as i64);
            match char {
                '#' => {
                    walls.insert(pos);
                }
                'S' => {
                    shelters.push(pos);
                }
                '@' => robots.push(pos),
                _ => (),
            }
        }
    }
    Region {
        walls,
        robots,
        shelters,
    }
}

fn count_instructions_1(region: Region) -> u64 {
    let mut states = HashSet::from([region.robots]);
    let mut visited = states.clone();
    let mut instructions_given = 0;
    loop {
        instructions_given += 1;
        states = states
            .iter()
            .flat_map(|state| possible_next_states_part_1(&region.walls, state))
            .filter(|state| !visited.contains(state))
            .collect();
        visited.extend(states.clone());
        if states
            .iter()
            .any(|state| is_goal_state(state, &region.shelters))
        {
            break;
        }
    }
    instructions_given
}

fn count_instructions_2(region: Region) -> i64 {
    let mut states = vec![(
        0 as i64,
        heuristic(&region.robots, &region.shelters),
        region.robots.clone(),
    )];
    let mut visited = vec![region.robots];
    loop {
        states.sort_by_key(|(g, h, _)| g + h);
        let selected = states.swap_remove(0);
        let new_states: Vec<_> = possible_next_states_part_2(&region.walls, &selected.2)
            .into_iter()
            .filter(|state| !visited.contains(state))
            .collect();

        let expanded: Vec<_> = new_states
            .iter()
            .map(|state| {
                (
                    selected.0 + 1,
                    heuristic(state, &region.shelters),
                    state.clone(),
                )
            })
            .collect();
        for e in &expanded {
            if is_goal_state(&e.2, &region.shelters) {
                return e.0;
            }
        }

        visited.extend(new_states.clone());

        states.extend(expanded);
    }
}

fn heuristic(robots: &Vec<(i64, i64)>, shelters: &Vec<(i64, i64)>) -> i64 {
    robots
        .iter()
        .zip(shelters.iter())
        .map(|(robot, shelter)| (robot.0 - shelter.0).abs() + (robot.1 - shelter.1).abs())
        .max()
        .unwrap()
}

fn part1(input: &str) {
    let answer: u64 = input
        .trim()
        .split("\n\n")
        .map(parse_input)
        .map(|region| {
            // We observe that robots are isolated in all regions
            region
                .robots
                .iter()
                .map(|robot| {
                    count_instructions_1(Region {
                        walls: region.walls.clone(),
                        robots: vec![*robot],
                        shelters: region.shelters.clone(),
                    })
                })
                .sum::<u64>()
        })
        .product();
    dbg!(answer);
}

fn part2(input: &str) {
    let answer: i64 = input
        .trim()
        .split("\n\n")
        .map(parse_input)
        .map(count_instructions_2)
        .product();
    dbg!(answer);
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    //part1(&input);
    part2(&input); //11424 for test input
}
