use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file_contents: String = fs::read_to_string("inputs/day03.txt")?;
    let grid = convert_text_to_grid(&file_contents);

    let square_count = count_squares(&grid);
    println!("Square Count: {square_count}");

    let rotated_square_count = count_rotated_squares(&grid);
    println!("Rotated Square Count: {rotated_square_count}");

    Ok(())
}

fn convert_text_to_grid(input: &str) -> Vec<Vec<bool>> {
    let mut grid: Vec<Vec<bool>> = Vec::new();

    for line in input.lines() {
        let mut row = Vec::new();
        for ch in line.chars() {
            row.push(ch == '#');
        }
        grid.push(row);
    }

    grid
}

fn count_squares(grid: &[Vec<bool>]) -> u32 {
    let mut count: u32 = 0;

    let width: usize = grid[0].len();
    let height: usize = grid.len();

    for row in 0..height {
        for col in 0..width {
            if grid[row][col] {
                for square_size in 1..(height - row).min(width - col) {
                    if grid[row][col + square_size]
                        && grid[row + square_size][col]
                        && grid[row + square_size][col + square_size]
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn is_tree(grid: &[Vec<bool>], row: isize, col: isize) -> bool {
    let height = grid.len() as isize;
    let width = grid[0].len() as isize;

    if row < 0 || col < 0 || row >= height || col >= width {
        return false;
    }

    grid[row as usize][col as usize]
}

fn count_rotated_squares(grid: &[Vec<bool>]) -> u32 {
    let mut count: u32 = 0;

    let height = grid.len() as isize;
    let width = grid[0].len() as isize;

    for row in 0..height {
        for col in 0..width {
            if is_tree(grid, row, col) {
                for d_row in 0..height {
                    for d_col in 1..width {
                        if is_tree(grid, row + d_row, col + d_col)
                            && is_tree(grid, row + d_row + d_col, col + d_col - d_row)
                            && is_tree(grid, row + d_col, col - d_row)
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_from_text(text: &str) -> u32 {
        count_squares(&convert_text_to_grid(text))
    }

    fn count_rotated_from_text(text: &str) -> u32 {
        count_rotated_squares(&convert_text_to_grid(text))
    }

    #[test]
    fn test_convert_text_to_grid() {
        let test_grid = r"#.#
..#";

        let expected = vec![vec![true, false, true], vec![false, false, true]];

        assert_eq!(convert_text_to_grid(test_grid), expected);
    }

    #[test]
    fn test_single_square() {
        let grid = r"#...#
.....
.....
.....
#...#";
        assert_eq!(count_from_text(grid), 1);

        let grid = r".#..#
.....
.....
.#..#
.....";
        assert_eq!(count_from_text(grid), 1);

        let grid = r".....
.....
.##..
.##..
.....";
        assert_eq!(count_from_text(grid), 1);

        let grid = r"#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(count_from_text(grid), 1);
    }

    #[test]
    fn test_two_squares() {
        let grid = r"#..#
.##.
.##.
#..#";
        assert_eq!(count_from_text(grid), 2);

        let grid = r"#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(count_from_text(grid), 2);

        let grid = r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(count_from_text(grid), 2);

        let grid = r".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(count_from_text(grid), 2);
    }

    #[test]
    fn test_many_squares() {
        let grid = r"#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(count_from_text(grid), 5);

        let grid = r"#####
#####
#####
#####
#####";
        assert_eq!(count_from_text(grid), 30);
    }

    #[test]
    fn test_rotated_single_square() {
        let grid = r"#...#
.....
.....
.....
#...#";
        assert_eq!(count_rotated_from_text(grid), 1);

        let grid = r".#...
....#
.....
#....
...#.";
        assert_eq!(count_rotated_from_text(grid), 1);

        let grid = r"..#..
.....
#...#
.....
..#..";
        assert_eq!(count_rotated_from_text(grid), 1);

        let grid = r"....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(count_rotated_from_text(grid), 1);
    }

    #[test]
    fn test_rotated_many_squares() {
        let grid = r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(count_rotated_from_text(grid), 6);

        let grid = r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(count_rotated_from_text(grid), 6);

        let grid = r"#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(count_rotated_from_text(grid), 5);

        let grid = r"#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(count_rotated_from_text(grid), 196);
    }
}
