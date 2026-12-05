use std::collections::HashSet;

fn part1() {
    let buttons = vec![
        //[bksp]
        |d| d / 10,
        //[9]
        |d| d * 10 + 9,
        //[2]
        |d| d * 10 + 2,
        // [*5]
        |d| d * 5,
        // [oct]
        |d| format!("{d:o}").parse().unwrap(),
        // [1->9]
        |d: u64| d.to_string().replace("1", "9").parse().unwrap(),
        // [0->3]
        |d: u64| {
            if d == 0 {
                3
            } else {
                d.to_string().replace("1", "9").parse().unwrap()
            }
        },
        // [*9]
        |d| d * 9,
        // [/2]
        |d| d / 2,
    ];

    let mut possible: HashSet<u64> = HashSet::new();
    possible.insert(0);

    for _ in 0..3 {
        let reachable: HashSet<_> = possible
            .iter()
            .flat_map(|d| buttons.iter().map(|b| b(*d)))
            .collect();
        possible.extend(reachable);
    }

    dbg!(possible.into_iter().sum::<u64>()); // Too low 14716
}

fn part2() {
    let buttons = vec![
        //[bksp]
        |d| d / 10,
        //[9]
        |d| d * 10 + 9,
        //[2]
        |d| d * 10 + 2,
        // [*5]
        |d| d * 5,
        // [oct]
        |d| format!("{d:o}").parse().unwrap(),
        // [1->9]
        |d: u64| d.to_string().replace("1", "9").parse().unwrap(),
        // [0->3]
        |d: u64| {
            if d == 0 {
                3
            } else {
                d.to_string().replace("0", "3").parse().unwrap()
            }
        },
        // [*9]
        |d| d * 9,
        // [/2]
        |d| d / 2,
    ];

    let mut possible: HashSet<u64> = HashSet::new();
    possible.insert(0);

    loop {
        let reachable: HashSet<_> = possible
            .iter()
            .flat_map(|d| buttons.iter().map(|b| b(*d)))
            .filter(|d| *d < 10000)
            .collect();
        if reachable.is_subset(&possible) {
            break;
        }
        possible.extend(reachable)
    }

    dbg!(possible.into_iter().sum::<u64>()); // Too low 39770017
}

fn main() {
    part1();
    part2();
}
