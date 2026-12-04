use crate::{Coord, Grid};

pub fn run(lines: &Vec<String>) {
    let grid = Grid::from_lines(lines);

    let squares: usize = grid
        .all_coords()
        .iter()
        .map(|c| squares_from(&grid, c, false))
        .sum();
    println!("day 3 part 1: {}", squares);

    let rotated_squares: usize = grid
        .all_coords()
        .iter()
        .map(|c| squares_from(&grid, c, true))
        .sum();
    println!("day 3 part 2: {}", rotated_squares);
}

fn squares_from(grid: &Grid, coord: &Coord, rotate: bool) -> usize {
    let mut squares = 0;
    for row in (coord.row + 1)..(grid.nrows as i32) {
        let d = row - coord.row;

        let rotate_upper_bound = if rotate { d } else { 1 };

        for rotate in 0..rotate_upper_bound {
            let top_left = Coord {
                row: coord.row,
                col: coord.col + rotate,
            };
            let top_right = Coord {
                row: coord.row + rotate,
                col: coord.col + d,
            };
            let bottom_right = Coord {
                row: coord.row + d,
                col: coord.col + d - rotate,
            };
            let bottom_left = Coord {
                row: coord.row + d - rotate,
                col: coord.col,
            };

            if grid.coords.get(&top_left) == Some(&String::from("#"))
                && grid.coords.get(&top_right) == Some(&String::from("#"))
                && grid.coords.get(&bottom_right) == Some(&String::from("#"))
                && grid.coords.get(&bottom_left) == Some(&String::from("#"))
            {
                squares += 1;
            }
        }
    }
    squares
}
