use std::{
    collections::{HashMap, HashSet},
    fs,
};

use regex::Regex;
use z3::{Solver, ast::Real};

fn part1(input: &str) {
    let coord_regex = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
    let relative_regex = Regex::new(r"^(\w+) is ((?:\+|-)\d+),((?:\+|-)\d+) from (\w+)$").unwrap();
    let between_regex = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    let mut coords: HashMap<&str, (i64, i64)> = HashMap::new();
    let mut relative: HashSet<(&str, &str, i64, i64)> = HashSet::new();
    let mut between: HashSet<(&str, &str, &str)> = HashSet::new();

    for line in input.lines() {
        if coord_regex.is_match(line.trim()) {
            let captures = coord_regex.captures(line.trim()).unwrap();
            let label = captures.get(1).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str().parse().unwrap();
            let y = captures.get(3).unwrap().as_str().parse().unwrap();
            coords.insert(label, (x, y));
        } else if relative_regex.is_match(line.trim()) {
            let captures = relative_regex.captures(line.trim()).unwrap();
            let label_a = captures.get(1).unwrap().as_str();
            let label_b = captures.get(4).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str().parse().unwrap();
            let y = captures.get(3).unwrap().as_str().parse().unwrap();
            relative.insert((label_a, label_b, x, y));
        } else if between_regex.is_match(line.trim()) {
            let captures = between_regex.captures(line.trim()).unwrap();
            let label_a = captures.get(1).unwrap().as_str();
            let label_b = captures.get(2).unwrap().as_str();
            let label_c = captures.get(3).unwrap().as_str();
            between.insert((label_a, label_b, label_c));
        }
    }

    loop {
        for r in relative.clone() {
            match coords.get(r.1) {
                Some((x, y)) => {
                    relative.remove(&r);
                    let new_x = x + r.2;
                    let new_y = y + r.3;
                    coords.insert(r.0, (new_x, new_y));
                }
                None => (),
            }
        }
        for r in between.clone() {
            if !coords.contains_key(r.1) || !coords.contains_key(r.2) {
                continue;
            }
            between.remove(&r);
            let (a_x, a_y) = coords.get(r.1).unwrap();
            let (b_x, b_y) = coords.get(r.2).unwrap();
            let new_x = (a_x + b_x) / 2;
            let new_y = (a_y + b_y) / 2;
            coords.insert(r.0, (new_x, new_y));
        }
        if coords.contains_key("SHOVEL") {
            break;
        }
    }
    dbg!(coords.get("SHOVEL").unwrap());
}

fn part2(input: &str) {
    let coord_regex = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
    let relative_regex = Regex::new(r"^(\w+) is ((?:\+|-)\d+),((?:\+|-)\d+) from (\w+)$").unwrap();
    let between_regex = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    let mut coords: HashMap<&str, (i64, i64)> = HashMap::new();
    let mut relative: HashSet<(&str, &str, i64, i64)> = HashSet::new();
    let mut between: HashSet<(&str, &str, &str)> = HashSet::new();
    let mut labels: HashSet<&str> = HashSet::new();

    // Categorize all lines and store them in an easier format
    for line in input.lines() {
        if coord_regex.is_match(line.trim()) {
            let captures = coord_regex.captures(line.trim()).unwrap();
            let label = captures.get(1).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str().parse().unwrap();
            let y = captures.get(3).unwrap().as_str().parse().unwrap();
            coords.insert(label, (x, y));
            labels.insert(label);
        } else if relative_regex.is_match(line.trim()) {
            let captures = relative_regex.captures(line.trim()).unwrap();
            let label_a = captures.get(1).unwrap().as_str();
            let label_b = captures.get(4).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str().parse().unwrap();
            let y = captures.get(3).unwrap().as_str().parse().unwrap();
            relative.insert((label_a, label_b, x, y));
            labels.insert(label_a);
            labels.insert(label_b);
        } else if between_regex.is_match(line.trim()) {
            let captures = between_regex.captures(line.trim()).unwrap();
            let label_a = captures.get(1).unwrap().as_str();
            let label_b = captures.get(2).unwrap().as_str();
            let label_c = captures.get(3).unwrap().as_str();
            between.insert((label_a, label_b, label_c));
            labels.insert(label_a);
            labels.insert(label_b);
            labels.insert(label_c);
        }
    }

    // Z3 time :(
    let constants: HashMap<&str, Real> = labels
        .into_iter()
        .map(|label| (label, Real::fresh_const(label)))
        .collect();

    let x_solver = Solver::new();
    let y_solver = Solver::new();

    // Coords we know
    for (label, (x, y)) in coords {
        x_solver.assert(constants.get(label).unwrap().eq(Real::from_rational(x, 1)));
        y_solver.assert(constants.get(label).unwrap().eq(Real::from_rational(y, 1)));
    }

    // relative
    for (label_a, label_b, x_diff, y_diff) in relative {
        let a = constants.get(label_a).unwrap();
        let b = constants.get(label_b).unwrap();

        x_solver.assert((a - b).eq(Real::from_rational(x_diff, 1)));
        y_solver.assert((a - b).eq(Real::from_rational(y_diff, 1)));
    }

    // between
    for (label_a, label_b, label_c) in between {
        let a = constants.get(label_a).unwrap();
        let b = constants.get(label_b).unwrap();
        let c = constants.get(label_c).unwrap();

        x_solver.assert((b - a).eq(a - c));
        y_solver.assert((b - a).eq(a - c));
    }

    let x = constants.get("X").unwrap();
    let x_solution = x_solver.solutions(x, false).next();
    let y_solution = y_solver.solutions(x, false).next();
    dbg!(x_solution, y_solution);
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    part1(&input.trim());
    part2(&input.trim());
}
