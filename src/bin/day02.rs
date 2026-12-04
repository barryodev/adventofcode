use std::collections::HashMap;
use std::fs;

const MAP: &str = "roygbv";
const MAX_DISTANCE_ORDER: &str = "rvbgyo";
const STARTING_LOCATION: char = 'r';

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("inputs/day02.txt")?;
    let distance = calculate_distance(&contents)?;

    println!("distance: {distance}");

    let max_distance = calculate_distance(&reorder_for_max_distance(&contents))?;

    println!("maximum distance: {max_distance}");

    Ok(())
}

fn calculate_distance(input: &str) -> Result<u32, String> {
    let mut distance: u32 = 0;
    let mut current_location: char = STARTING_LOCATION;

    for current_letter in input.trim().chars() {
        let position_one = MAP
            .find(current_location)
            .ok_or_else(|| format!("failed to find '{current_location}', check input"))?
            as u32;
        let position_two = MAP
            .find(current_letter)
            .ok_or_else(|| format!("failed to find '{current_letter}', check input"))?
            as u32;

        if position_one == position_two {
            distance += 6;
        } else if position_one < position_two {
            distance += position_two - position_one;
        } else {
            distance += 6 - (position_one - position_two);
        }

        current_location = current_letter;
    }

    Ok(distance)
}

fn reorder_for_max_distance(input: &str) -> String {
    let mut location_counts: HashMap<char, usize> = HashMap::new();

    for current_char in input.trim().chars() {
        *location_counts.entry(current_char).or_insert(0) += 1;
    }

    MAX_DISTANCE_ORDER
        .chars()
        .map(|location| find_path_for_location(&location_counts, location))
        .collect()
}

fn find_path_for_location(location_counts: &HashMap<char, usize>, target_location: char) -> String {
    let mut new_path = String::new();
    if let Some(count) = location_counts.get(&target_location) {
        new_path.push_str(&target_location.to_string().repeat(*count));
    }
    new_path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_distance() {
        assert_eq!(calculate_distance("roygbv"), Ok(11));
        assert_eq!(calculate_distance("vbgyor"), Ok(30));
        assert_eq!(calculate_distance("vvvvvv"), Ok(35));
    }

    #[test]
    fn test_calculate_distance_failure() {
        assert_eq!(
            calculate_distance("wwwwww"),
            Err("failed to find 'w', check input".to_string())
        );

        assert_eq!(
            calculate_distance("bzzzzz"),
            Err("failed to find 'z', check input".to_string())
        );
    }

    #[test]
    fn test_calculate_distance_empty_input() {
        assert_eq!(calculate_distance(""), Ok(0));
    }

    #[test]
    fn test_find_path_for_location() {
        let test_input = HashMap::from([('a', 5), ('c', 3)]);
        assert_eq!(find_path_for_location(&test_input, 'a'), "aaaaa");
        assert_eq!(find_path_for_location(&test_input, 'b'), "");
        assert_eq!(find_path_for_location(&test_input, 'c'), "ccc");
    }

    #[test]
    fn test_reorder_for_max_distance() {
        assert_eq!(reorder_for_max_distance("rybryb"), "rrbbyy");
        assert_eq!(reorder_for_max_distance("vrvbvg"), "rvvvbg");
    }

    #[test]
    fn test_max_distance() {
        assert_eq!(
            calculate_distance(&reorder_for_max_distance("rybryb")),
            Ok(32)
        );
        assert_eq!(
            calculate_distance(&reorder_for_max_distance("vrvbvg")),
            Ok(33)
        );
        assert_eq!(
            calculate_distance(&reorder_for_max_distance("groovyyoyo")),
            Ok(55)
        );
        assert_eq!(
            calculate_distance(&reorder_for_max_distance("roygbvroygbvroygbv")),
            Ok(103)
        );
    }
}
