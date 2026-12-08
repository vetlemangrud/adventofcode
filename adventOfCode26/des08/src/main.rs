use std::{fs, str::FromStr};

fn part1(seed: &str, start: usize, length: usize) {
    let goal_len = start + length;
    let mut n = 1;
    let mut code = String::from_str(seed).unwrap();
    loop {
        let slice = &code.clone()[(n - 1)..(n + n - 1)];
        slice.chars().rev().for_each(|c| code.push(c));
        n += 1;
        if code.len() >= goal_len {
            break;
        }
    }
    let password = &code[(start - 1)..(start + length - 1)];
    dbg!(password);
}

fn part2(seed: &str, start: usize, length: usize) {
    let start = start + 100000000000000;
    let mut password = String::new();
    for i in start..(start + length) {
        password.push(find_char_at_pos(seed, i));
    }
    dbg!(password);
}

fn find_char_at_pos(seed: &str, pos: usize) -> char {
    if pos <= seed.len() {
        return seed.chars().skip(pos - 1).next().unwrap();
    }
    // len = seed + (n * (n+1))/2
    // 2(len - seed) = n * (n+1)
    // 2(len - seed) = n2 + n
    // n2 + n + 2(seed - len) = 0
    // abc-formelen lets go
    let n = ((-1.0 + ((1.0 - 8.0 * seed.len() as f64 + 8.0 * pos as f64) as f64).sqrt()) / 2.0)
        .ceil() as i64;
    // abcde a cb edc
    // seed: abcde, pos: 10 (char: e)
    let len_before_n = (n * (n - 1)) / 2;
    let pos_in_n = pos as i64 - len_before_n - seed.len() as i64;
    let same_as_pos = n - 1 + n - pos_in_n + 1;
    if same_as_pos as usize >= pos {
        dbg!(n);
        dbg!(len_before_n);
        dbg!(pos_in_n);
        dbg!(pos);
        dbg!(same_as_pos);
        panic!("same_as_pos >= pos");
    }
    find_char_at_pos(seed, same_as_pos as usize)
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let mut lines = input.lines();
    let seed = &lines.next().unwrap()[6..];
    let start: usize = lines.next().unwrap()[16..].parse().unwrap();
    let length: usize = lines.next().unwrap()[17..].parse().unwrap();
    part1(seed, start, length);
    part2(seed, start, length);
}
