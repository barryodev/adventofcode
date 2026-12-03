use std::fs;

fn main() {
    let contents = fs::read_to_string("inputs/day02.txt").expect("counldn't read file");

    let mut distance : u32 = 0;
    let mut current_location : char = 'r';
    let map : &str = "roygbv";

    for current_letter in contents.trim().chars() {
        let position_one = map.find(current_location).unwrap() as u32;
        let position_two = map.find(current_letter).unwrap() as u32;

        if position_one == position_two {
            distance += 6;
        } else if position_one < position_two {
            distance += position_two - position_one
        } else if position_one > position_two {
            distance += 6 - (position_one - position_two) 
        }

        current_location = current_letter
    }

    println!("{distance}")

}