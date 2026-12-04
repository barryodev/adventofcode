use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("inputs/day02.txt")?;
    let distance = calculate_distance(&contents)?;

    println!("{distance}");

    Ok(())
}

fn calculate_distance(input: &str) -> Result<u32, String> {
    let mut distance: u32 = 0;
    let mut current_location: char = 'r';
    let map: &str = "roygbv";

    for current_letter in input.trim().chars() {
        let position_one = map
            .find(current_location)
            .ok_or_else(|| format!("failed to find '{current_location}', check input"))?
            as u32;
        let position_two = map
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
}
