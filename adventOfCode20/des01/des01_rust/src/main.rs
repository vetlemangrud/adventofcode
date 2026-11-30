use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let nums: Vec<i32> = input.lines().map(|l| l.parse().unwrap()).collect();
    for i in 0..nums.len() - 1 {
        for j in i..nums.len() {
            let a = nums[i];
            let b = nums[j];
            if a + b == 2020 {
                println!("{} {} {}", a, b, a * b)
            }
        }
    }
    println!("Hello, world!");
}
