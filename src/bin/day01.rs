use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

fn main() {
    let contents = fs::read_to_string("inputs/day01.txt").expect("couldn't read file");

    let sorted_counts = sort_the_counts(&contents);

    let most_result: u32 = find_the_most_common(&sorted_counts);

    println!("most result: {most_result}");

    let least_result: u32 = find_the_least_common(&sorted_counts);

    println!("least result: {least_result}");
}

fn sort_the_counts(input: &str) -> Vec<(u32, u32)> {
    let mut counts: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        let key: u32 = line.trim().parse().expect("not a number");
        *counts.entry(key).or_insert(0) += 1;
    }

    let mut sorted_counts: Vec<(u32, u32)> = counts.into_iter().collect();
    sorted_counts.sort_by_key(|p| Reverse(p.1));

    sorted_counts
}

fn find_the_most_common(sorted_counts: &[(u32, u32)]) -> u32 {
    sorted_counts.iter().take(3).map(|p| p.0).product()
}

fn find_the_least_common(sorted_counts: &[(u32, u32)]) -> u32 {
    sorted_counts.iter().rev().take(3).map(|p| p.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57\n\
                        57\n\
                        55\n\
                        57\n\
                        76\n\
                        78\n\
                        57\n\
                        45\n\
                        43\n\
                        78\n\
                        43\n\
                        76\n\
                        43\n\
                        78\n\
                        57\n\
                        45\n\
                        57\n\
                        76\n\
                        43\n\
                        43\n\
                        76";

    fn example_sorted_counts() -> Vec<(u32, u32)> {
        sort_the_counts(INPUT)
    }

    #[test]
    fn test_sort_the_counts() {
        let sorted_counts = example_sorted_counts();

        assert_eq!(sorted_counts[0], (57, 6));

        assert_eq!(sorted_counts[1], (43, 5));

        assert_eq!(sorted_counts[2], (76, 4));
    }

    #[test]
    fn test_find_the_most_common() {
        let sorted_counts = example_sorted_counts();

        assert_eq!(find_the_most_common(&sorted_counts), 186276);
    }

    #[test]
    fn test_find_the_least_common() {
        let sorted_counts = example_sorted_counts();

        assert_eq!(find_the_least_common(&sorted_counts), 193050);
    }
}
