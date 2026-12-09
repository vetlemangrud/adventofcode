use std::{
    collections::{HashMap, HashSet},
    fs,
};

fn char_to_neighbors(char: char) -> Option<[bool; 4]> {
    match char {
        '#' => Some([false, false, false, false]),
        '|' => Some([true, false, true, false]),
        '-' => Some([false, true, false, true]),
        'F' => Some([false, true, true, false]),
        '7' => Some([false, false, true, true]),
        'L' => Some([true, true, false, false]),
        'J' => Some([true, false, false, true]),
        _ => None,
    }
}
fn neighbors_to_char(neighbors: [bool; 4]) -> Option<char> {
    match neighbors {
        [false, false, false, false] => Some('#'),
        [true, false, true, false] => Some('|'),
        [false, true, false, true] => Some('-'),
        [false, true, true, false] => Some('F'),
        [false, false, true, true] => Some('7'),
        [true, true, false, false] => Some('L'),
        [true, false, false, true] => Some('J'),
        _ => None,
    }
}

fn char_to_base_cost(char: char) -> Option<i64> {
    match char {
        '|' => Some(2),
        '-' => Some(3),
        'F' => Some(5),
        '7' => Some(7),
        'L' => Some(11),
        'J' => Some(13),
        _ => None,
    }
}

fn pos_to_neighbors(
    known: &HashMap<(i64, i64), [bool; 4]>,
    width: i64,
    height: i64,
    (x, y): (i64, i64),
) -> [Option<bool>; 4] {
    let directions = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    directions
        .iter()
        .enumerate()
        .map(|(dir_i, dir)| {
            let n_x = x + dir.0;
            let n_y = y + dir.1;
            if n_x < 0 || n_x >= width || n_y < 0 || n_y >= height {
                Some(false)
            } else {
                known
                    .get(&(n_x, n_y))
                    .and_then(|n| Some(n[(dir_i + 2) % 4]))
            }
        })
        .collect::<Vec<_>>()
        .as_slice()
        .try_into()
        .unwrap()
}

fn part1(input: &str) {
    //(x,y)
    //[up, right, down, left]
    let mut known: HashMap<(i64, i64), [bool; 4]> = HashMap::new();
    let mut width: i64 = 0;
    let mut height: i64 = 0;

    // Register existing traces
    for (y, line) in input.trim().lines().enumerate() {
        width = line.len() as i64;
        height += 1;
        for (x, char) in line.trim().chars().enumerate() {
            match char_to_neighbors(char) {
                Some(neighbors) => {
                    known.insert((x as i64, y as i64), neighbors);
                }
                None => (),
            };
        }
    }

    // Deduce
    let mut known_len = known.len();
    loop {
        for y in 0..height {
            for x in 0..width {
                if known.contains_key(&(x, y)) {
                    continue;
                }
                let neighbors = pos_to_neighbors(&known, width, height, (x as i64, y as i64));
                if neighbors.into_iter().filter(|n| *n == Some(true)).count() == 2 {
                    let neighbor_arr: [bool; 4] = neighbors.map(|n| match n {
                        Some(x) => x,
                        None => false,
                    });

                    known.insert((x, y), neighbor_arr);
                } else if neighbors.into_iter().filter(|n| *n == Some(false)).count() == 2 {
                    let neighbor_arr: [bool; 4] = neighbors.map(|n| match n {
                        Some(x) => x,
                        None => true,
                    });

                    known.insert((x, y), neighbor_arr);
                }
            }
        }
        if known.len() == known_len {
            break;
        } else {
            known_len = known.len();
        }
    }

    // Visualize
    for y in 0..height {
        for x in 0..width {
            let char = known
                .get(&(x, y))
                .and_then(|n| neighbors_to_char(*n))
                .unwrap_or('.');
            print!("{}", char);
        }
        println!();
    }

    // Calc cost
    let mut cost = 0;
    for y in 0..height {
        for x in 0..width {
            let base = known
                .get(&(x, y))
                .and_then(|n| neighbors_to_char(*n))
                .and_then(|c| char_to_base_cost(c))
                .unwrap_or(0);
            let position_factor = 1 + y as i64 + 1000 * x as i64;
            cost += base * position_factor;
        }
    }
    dbg!(cost);
}

fn unknown_to_possible(neighbors: [Option<bool>; 4]) -> HashSet<[bool; 4]> {
    [
        [true, false, true, false],
        [false, true, false, true],
        [false, true, true, false],
        [false, false, true, true],
        [true, true, false, false],
        [true, false, false, true],
    ]
    .into_iter()
    .filter(|option| {
        option
            .iter()
            .enumerate()
            .all(|(i, o)| neighbors[i].is_none_or(|n| n == *o))
    })
    .collect()
}

fn loops_correctly(known: &HashMap<(i64, i64), [bool; 4]>, start: (i64, i64)) -> bool {
    let directions = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    let mut visited: Vec<(i64, i64)> = vec![start];
    loop {
        let head = visited.last().unwrap();
        let head_neighbors = known.get(head);
        if head_neighbors.is_none() {
            return true;
        }
        let next = head_neighbors
            .unwrap()
            .into_iter()
            .enumerate()
            .filter(|(_, b)| **b)
            .map(|(i, _)| (head.0 + directions[i].0, head.1 + directions[i].1))
            .filter(|c| !visited.contains(c))
            .next();
        match next {
            Some(n) => visited.push(n),
            None => break,
        };
    }
    known
        .iter()
        .all(|((x, y), n)| neighbors_to_char(*n).unwrap() == '#' || visited.contains(&(*x, *y)))
}

fn solve(
    known: &HashMap<(i64, i64), [bool; 4]>,
    width: i64,
    height: i64,
) -> Option<HashMap<(i64, i64), [bool; 4]>> {
    for y in 0..height {
        for x in 0..width {
            if known.contains_key(&(x, y)) {
                continue;
            }
            let possible = unknown_to_possible(pos_to_neighbors(known, width, height, (x, y)));
            return possible
                .into_iter()
                .filter_map(|neighbors| {
                    let mut new_known = known.clone();
                    new_known.insert((x, y), neighbors);
                    if loops_correctly(&new_known, (x, y)) {
                        solve(&new_known, width, height)
                    } else {
                        None
                    }
                })
                .filter(|k| loops_correctly(k, (0, 0)))
                .next();
        }
    }
    Some(known.clone())
}

fn part2(input: &str) {
    //(x,y)
    //[up, right, down, left]
    let mut known: HashMap<(i64, i64), [bool; 4]> = HashMap::new();
    let mut width: i64 = 0;
    let mut height: i64 = 0;

    // Register existing traces
    for (y, line) in input.trim().lines().enumerate() {
        width = line.len() as i64;
        height += 1;
        for (x, char) in line.trim().chars().enumerate() {
            match char_to_neighbors(char) {
                Some(neighbors) => {
                    known.insert((x as i64, y as i64), neighbors);
                }
                None => (),
            };
        }
    }

    // Deduce
    let mut known_len = known.len();
    loop {
        for y in 0..height {
            for x in 0..width {
                if known.contains_key(&(x, y)) {
                    continue;
                }
                let neighbors = pos_to_neighbors(&known, width, height, (x as i64, y as i64));
                if neighbors.into_iter().filter(|n| *n == Some(true)).count() == 2 {
                    let neighbor_arr: [bool; 4] = neighbors.map(|n| match n {
                        Some(x) => x,
                        None => false,
                    });

                    known.insert((x, y), neighbor_arr);
                } else if neighbors.into_iter().filter(|n| *n == Some(false)).count() == 2 {
                    let neighbor_arr: [bool; 4] = neighbors.map(|n| match n {
                        Some(x) => x,
                        None => true,
                    });

                    known.insert((x, y), neighbor_arr);
                }
            }
        }
        if known.len() == known_len {
            break;
        } else {
            known_len = known.len();
        }
    }

    let solution = solve(&known, width, height).unwrap();

    // Visualize
    for y in 0..height {
        for x in 0..width {
            let char = solution
                .get(&(x, y))
                .and_then(|n| neighbors_to_char(*n))
                .unwrap_or('.');
            print!("{}", char);
        }
        println!();
    }

    // Calc cost
    let mut cost = 0;
    for y in 0..height {
        for x in 0..width {
            let base = solution
                .get(&(x, y))
                .and_then(|n| neighbors_to_char(*n))
                .and_then(|c| char_to_base_cost(c))
                .unwrap_or(0);
            let position_factor = 1 + y as i64 + 1000 * x as i64;
            cost += base * position_factor;
        }
    }
    dbg!(cost);
}
fn main() {
    let input = fs::read_to_string("input").unwrap();
    //part1(&input);
    part2(&input);
}
