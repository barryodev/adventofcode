use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;
use std::fs;
use std::num::ParseIntError;

fn main() -> Result<(), Box<dyn Error>> {
    let file_contents: String = fs::read_to_string("inputs/day06.txt")?;

    let middle_id: u32 = find_connections_middle(&file_contents)?;
    println!("Middle ID: {middle_id}");

    Ok(())
}

fn find_connections_middle(input: &str) -> Result<u32, Box<dyn Error>> {
    let connections = parse_connections(input)?;

    let side = connections.len().isqrt();
    if side * side != connections.len() || side % 2 == 0 {
        return Err("lights input doesn't form an odd-sized square grid".into());
    }

    let interior_lights: Vec<u32> = connections
        .iter()
        .filter(|(_, neighbours)| is_interior(neighbours))
        .map(|(id, _)| *id)
        .collect();

    for current_light in interior_lights {
        if find_nearest_border_distance(current_light, &connections) == Some(side / 2) {
            return Ok(current_light);
        }
    }

    Err("failed to find middle".into())
}

fn find_nearest_border_distance(
    start_id: u32,
    connections: &HashMap<u32, HashSet<u32>>,
) -> Option<usize> {
    let mut frontier: VecDeque<(u32, usize)> = VecDeque::new();
    frontier.push_back((start_id, 0));

    let mut visited: HashSet<u32> = HashSet::new();
    visited.insert(start_id);

    while let Some((id, depth)) = frontier.pop_front() {
        let neighbours = connections.get(&id)?;

        if is_border(neighbours) {
            return Some(depth);
        }

        for &current_neighbour in neighbours {
            if visited.insert(current_neighbour) {
                frontier.push_back((current_neighbour, depth + 1));
            }
        }
    }

    None
}

fn parse_connections(input: &str) -> Result<HashMap<u32, HashSet<u32>>, ParseIntError> {
    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input.lines() {
        if let Some((id_string, neighbour_string)) = line.split_once('-') {
            let id: u32 = id_string.parse()?;
            let neighbours: Vec<u32> = neighbour_string
                .split(',')
                .map(|s| s.parse::<u32>())
                .collect::<Result<_, _>>()?;

            for current_neighbour in neighbours {
                connections.entry(id).or_default().insert(current_neighbour);
                connections.entry(current_neighbour).or_default().insert(id);
            }
        }
    }

    Ok(connections)
}

fn is_interior(neighbours: &HashSet<u32>) -> bool {
    neighbours.len() == 4
}

fn is_border(neighbours: &HashSet<u32>) -> bool {
    neighbours.len() < 4
}

#[cfg(test)]
mod tests {

    use super::*;

    const TEST_CONNECTIONS_GOOD: &str = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    const TEST_CONNECTIONS_BAD: &str = r"7-8
6-9,8
1-4,6
1-blah
9-2,4
3-1
8-3";

    #[test]
    fn test_find_connections_middle() {
        assert_eq!(find_connections_middle(TEST_CONNECTIONS_GOOD).unwrap(), 6)
    }

    #[test]
    fn test_parse_connections() {
        let expected = HashMap::from([
            (1, HashSet::from([3, 4, 6])),
            (2, HashSet::from([5, 9])),
            (3, HashSet::from([1, 8])),
            (4, HashSet::from([1, 9])),
            (5, HashSet::from([2, 6, 7])),
            (6, HashSet::from([1, 5, 8, 9])),
            (7, HashSet::from([5, 8])),
            (8, HashSet::from([3, 6, 7])),
            (9, HashSet::from([2, 4, 6])),
        ]);
        assert_eq!(parse_connections(TEST_CONNECTIONS_GOOD), Ok(expected));

        assert!(parse_connections(TEST_CONNECTIONS_BAD).is_err());
    }

    #[test]
    fn test_find_nearest_border_distance() {
        let connections = parse_connections(TEST_CONNECTIONS_GOOD).unwrap();
        assert_eq!(find_nearest_border_distance(6, &connections), Some(1));
        assert_eq!(find_nearest_border_distance(9, &connections), Some(0));
        assert_eq!(find_nearest_border_distance(11, &connections), None);
    }
}
