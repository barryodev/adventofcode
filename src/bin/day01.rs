use std::fs;
use std::collections::HashMap;
use std::cmp::Reverse;

fn main() {
    let contents = fs::read_to_string("inputs/day01.txt").expect("couldn't read file");

    let mut counts: HashMap<u32, u32> = HashMap::new();

    for line in contents.lines() {
        let key: u32 = line.trim().parse().expect("not a number");
        *counts.entry(key).or_insert(0) += 1;
    }

    let mut sorted_counts: Vec<(u32, u32)> = counts.into_iter().collect();
    sorted_counts.sort_by_key(|p| Reverse(p.1));

    let most_result: u32 = sorted_counts.iter().take(3).map(|p|p.0).product();

     println!("most result: {most_result}");

    let least_result: u32 = sorted_counts.iter().rev().take(3).map(|p|p.0).product();

    println!("least result: {least_result}");


}