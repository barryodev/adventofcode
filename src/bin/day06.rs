use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;
use std::fs;
use std::num::ParseIntError;

const KNOWN_LIGHTS: [(u32, (i32, i32)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

fn main() -> Result<(), Box<dyn Error>> {
    let file_contents: String = fs::read_to_string("inputs/day06.txt")?;

    let connections = parse_connections(&file_contents)?;

    let middle_id: u32 = find_connections_middle(&connections)?;
    println!("Middle ID: {middle_id}");

    let placed_lights =
        place_all_lights(middle_id, &connections).ok_or("Failed to place lights :(")?;

    let puzzle_position: (i32, i32) = find_puzzle_position(&placed_lights, KNOWN_LIGHTS, 2026)
        .ok_or("failed to find puzzle position :(")?;
    let (x, y) = puzzle_position;
    println!("Light 2026 position: {x},{y}");
    Ok(())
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

fn find_connections_middle(
    connections: &HashMap<u32, HashSet<u32>>,
) -> Result<u32, Box<dyn Error>> {
    let side = connections.len().isqrt();
    if side * side != connections.len() || side.is_multiple_of(2) {
        return Err("lights input doesn't form an odd-sized square grid".into());
    }

    let interior_lights: Vec<u32> = connections
        .iter()
        .filter(|(_, neighbours)| is_interior(neighbours))
        .map(|(id, _)| *id)
        .collect();

    for current_light in interior_lights {
        if find_nearest_border_distance(current_light, connections) == Some(side / 2) {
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

const ORIGIN: (i32, i32) = (0, 0);

// went with BFS approach from the middle when filling row by row would have been much simplier
fn place_all_lights(
    middle_id: u32,
    connections: &HashMap<u32, HashSet<u32>>,
) -> Option<HashMap<u32, (i32, i32)>> {
    let mut placed_lights: HashMap<u32, (i32, i32)> = HashMap::new();
    placed_lights.insert(middle_id, ORIGIN);

    let mut frontier: VecDeque<u32> = VecDeque::new();

    let (middle_opposites, middle_right_angles) =
        find_opposites_and_right_angles(middle_id, connections)?;

    placed_lights.insert(middle_opposites[0], (1, 0));
    placed_lights.insert(middle_opposites[1], (-1, 0));
    placed_lights.insert(middle_right_angles[0], (0, 1));
    placed_lights.insert(middle_right_angles[1], (0, -1));

    for id in middle_opposites.into_iter().chain(middle_right_angles) {
        let neighbours = connections.get(&id)?;

        for current_neighbour in neighbours {
            if !placed_lights.contains_key(current_neighbour) {
                frontier.push_back(*current_neighbour);
            }
        }
    }

    while let Some(current_light) = frontier.pop_front() {
        if placed_lights.contains_key(&current_light) {
            continue;
        }
        let neighbours = connections.get(&current_light)?;
        let placed_neighbours: Vec<u32> = neighbours
            .iter()
            .filter(|&id| placed_lights.contains_key(id))
            .copied()
            .collect();

        let position = match placed_neighbours.as_slice() {
            // On a straight line out from the middle: carry on from q through p
            [p] => {
                let (opposites, right_angles) = find_opposites_and_right_angles(*p, connections)?;
                let pair = if opposites.contains(&current_light) {
                    opposites
                } else {
                    right_angles
                };
                let q = pair.iter().find(|&id| id != &current_light)?;
                let &(px, py) = placed_lights.get(p)?;
                let &(qx, qy) = placed_lights.get(q)?;
                (px + (px - qx), (py + py - qy))
            }
            // Off those lines: a, b, c and this light make a square, with c in the opposite corner
            [a, b] => {
                let a_neighbours = connections.get(a)?;
                let b_neighbours = connections.get(b)?;

                let c = a_neighbours
                    .iter()
                    .find(|&id| id != &current_light && b_neighbours.contains(id))?;
                let &(ax, ay) = placed_lights.get(a)?;
                let &(bx, by) = placed_lights.get(b)?;
                let &(cx, cy) = placed_lights.get(c)?;
                (ax + bx - cx, ay + by - cy)
            }
            _ => return None,
        };
        placed_lights.insert(current_light, position);

        for current_neighbour in neighbours {
            if !placed_lights.contains_key(current_neighbour) {
                frontier.push_back(*current_neighbour);
            }
        }
    }

    if placed_lights.len() != connections.len() {
        return None;
    }

    Some(placed_lights)
}

fn is_interior(neighbours: &HashSet<u32>) -> bool {
    neighbours.len() == 4
}

fn is_border(neighbours: &HashSet<u32>) -> bool {
    neighbours.len() < 4
}

fn find_opposites_and_right_angles(
    id: u32,
    connections: &HashMap<u32, HashSet<u32>>,
) -> Option<(Vec<u32>, Vec<u32>)> {
    let mut opposites: Vec<u32> = Vec::new();
    let mut right_angles: Vec<u32> = Vec::new();

    let neighbours = connections.get(&id)?;
    let neighbours_vec: Vec<u32> = neighbours.iter().copied().collect();

    let first_id = neighbours_vec[0];
    let first_neighbours = connections.get(&first_id)?;
    opposites.push(first_id);

    for &current_id in &neighbours_vec[1..] {
        let current_neighbours = connections.get(&current_id)?;

        if first_neighbours.intersection(current_neighbours).count() < 2 {
            opposites.push(current_id);
        } else {
            right_angles.push(current_id);
        }
    }

    Some((opposites, right_angles))
}

fn find_puzzle_position(
    placed_lights: &HashMap<u32, (i32, i32)>,
    known_lights: [(u32, (i32, i32)); 3],
    target_id: u32,
) -> Option<(i32, i32)> {
    let [(id_1, goal_1), (id_2, goal_2), (id_3, goal_3)] = known_lights;

    let &my_light_1 = placed_lights.get(&id_1)?;
    let &my_light_2 = placed_lights.get(&id_2)?;
    let &my_light_3 = placed_lights.get(&id_3)?;
    let &my_target = placed_lights.get(&target_id)?;

    let mut my_vector_to_2 = get_vector(my_light_1, my_light_2);
    let mut my_vector_to_3 = get_vector(my_light_1, my_light_3);
    let mut my_vector_to_target = get_vector(my_light_1, my_target);

    let goal_vector_to_2 = get_vector(goal_1, goal_2);
    let goal_vector_to_3 = get_vector(goal_1, goal_3);

    for _ in 0..=1 {
        for _ in 0..=3 {
            if my_vector_to_2 == goal_vector_to_2 && my_vector_to_3 == goal_vector_to_3 {
                return Some((
                    goal_1.0 + my_vector_to_target.0,
                    goal_1.1 + my_vector_to_target.1,
                ));
            }
            my_vector_to_2 = turn(my_vector_to_2);
            my_vector_to_3 = turn(my_vector_to_3);
            my_vector_to_target = turn(my_vector_to_target);
        }
        my_vector_to_2 = flip(my_vector_to_2);
        my_vector_to_3 = flip(my_vector_to_3);
        my_vector_to_target = flip(my_vector_to_target);
    }

    None
}

fn get_vector(from: (i32, i32), to: (i32, i32)) -> (i32, i32) {
    (to.0 - from.0, to.1 - from.1)
}

fn turn(vector: (i32, i32)) -> (i32, i32) {
    (vector.1, -vector.0)
}

fn flip(vector: (i32, i32)) -> (i32, i32) {
    (-vector.0, vector.1)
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

    fn sort_result(opposites: Vec<u32>, right_angles: Vec<u32>) -> [Vec<u32>; 2] {
        let mut pairs = [opposites, right_angles];
        for pair in &mut pairs {
            pair.sort();
        }
        pairs.sort();
        pairs
    }

    #[test]
    fn test_find_connections_middle() {
        let connections = parse_connections(TEST_CONNECTIONS_GOOD).unwrap();
        assert_eq!(find_connections_middle(&connections).unwrap(), 6)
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

    #[test]
    fn test_place_all_lights() {
        let connections = parse_connections(TEST_CONNECTIONS_GOOD).unwrap();
        let result = place_all_lights(6, &connections).unwrap();
        assert_eq!(*result.get(&6).unwrap(), (0, 0));

        assert_eq!(place_all_lights(11, &connections), None);
    }

    #[test]
    fn test_find_opposites_and_right_angles() {
        let connections = parse_connections(TEST_CONNECTIONS_GOOD).unwrap();

        let (opposites, right_angles) = find_opposites_and_right_angles(6, &connections).unwrap();
        let pairs = sort_result(opposites, right_angles);
        assert_eq!(pairs, [vec![1, 5], vec![8, 9]]);

        let (opposites, right_angles) = find_opposites_and_right_angles(9, &connections).unwrap();
        let pairs = sort_result(opposites, right_angles);
        assert_eq!(pairs, [vec![2, 4], vec![6]]);

        let (opposites, right_angles) = find_opposites_and_right_angles(4, &connections).unwrap();
        let pairs = sort_result(opposites, right_angles);
        assert_eq!(pairs, [vec![1], vec![9]]);

        assert_eq!(find_opposites_and_right_angles(11, &connections), None);
    }

    #[test]
    fn test_find_puzzle_position() {
        let connections = parse_connections(TEST_CONNECTIONS_GOOD).unwrap();
        let placed_lights = place_all_lights(6, &connections).unwrap();
        let known_lights = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

        assert_eq!(
            find_puzzle_position(&placed_lights, known_lights, 7),
            Some((12, 22))
        );
    }
}
