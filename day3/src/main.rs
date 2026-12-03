use anyhow::Result;
use utils::{Grid, GridBuilder};

fn parse_line(context: &mut GridBuilder<char>, line: String) -> Result<()> {
    context.add_row(line.chars())?;
    Ok(())
}

fn is_tree(c: &char) -> bool {
    '#' == *c
}

fn is_tree_at(grid: &Grid<char>, row: usize, col: usize) -> bool {
    if !grid.in_bounds(row, col) {
        return false;
    }
    let possible_tree = grid.get(row, col).unwrap();
    is_tree(&possible_tree)
}

fn is_tree_at_tup(grid: &Grid<char>, row_col: (usize, usize)) -> bool {
    is_tree_at(grid, row_col.0, row_col.1)
}

///Function taking (grid, steps, row, col) and returning the number of squares found for the given top left
type SquareCounter = fn(&Grid<char>, usize, usize, usize) -> usize;

fn calculate(grid: &Grid<char>, square_counter: SquareCounter) -> usize {
    let mut squares: usize = 0;
    //search for each size of square in the grid - steps is the number we add to the index for a square
    for steps in 1..grid.width().max(grid.height()) {
        //starting at the topleft, search for the square
        for row in 0..(grid.height() - steps) {
            for col in 0..(grid.width() - steps) {
                squares += square_counter(grid, steps, row, col)
            }
        }
    }
    squares
}

fn part1(grid: &Grid<char>) -> usize {
    calculate(grid, |grid, steps, row, col| {
        //top left
        if is_tree_at(grid, row, col) &&
            //top right
            is_tree_at(grid, row, col + steps) &&
            //bottom left
            is_tree_at(grid, row + steps, col) &&
            //bottom right
            is_tree_at(grid, row + steps, col + steps)
        {
            1
        } else {
            0
        }
    })
}

fn part2(grid: &Grid<char>) -> usize {
    calculate(grid, |grid, steps, row, col| {
        let mut squares = 0;
        //Also account for rotations, we try all rotations that would include this top left (if it's a tree)

        let top_left = (row, col);
        if is_tree_at_tup(grid, top_left) {
            let max_rotations = (grid.height() - row).max(grid.width() - col);
            for rotation in 0..max_rotations {
                if !(col >= rotation && col + steps >= rotation) {
                    continue;
                }

                let top_right = (row + rotation, col + steps);
                let bottom_left = (row + steps, col - rotation);
                let bottom_right = (row + steps + rotation, col + steps - rotation);

                let found = is_tree_at_tup(grid, top_right) &&
                    is_tree_at_tup(grid, bottom_left) &&
                    is_tree_at_tup(grid, bottom_right);

                if found || (
                    grid.in_bounds_tup(top_right) &&
                    grid.in_bounds_tup(bottom_left) &&
                    grid.in_bounds_tup(bottom_right)
                ){
                    let mut square_grid = grid.empty_copy(&'.');
                    square_grid.set_tup(top_left,'#').unwrap();
                    square_grid.set_tup(top_right, '#').unwrap();
                    square_grid.set_tup(bottom_left, '#').unwrap();
                    square_grid.set_tup(bottom_right, '#').unwrap();
                    println!("---\nfound={}, ({},{}) steps={}, rotation={}\n{}\n", found, row, col, steps, rotation, square_grid);
                }

                if found {
                    squares += 1
                };
            }
        }
        squares
    })
}

fn main() {
    let grid: Grid<char> = utils::parse_lines(
        // "test-input.txt",
        // "test-input-1-rot.txt",
        // "test-input-2.txt",
        // "test-input-5.txt",
        // "test-input-6-rot.txt",
        "test-input-5-rot.txt",
        // "test-input-30.txt",
        // "test-input-196-rot.txt",
        // "input.txt",
        GridBuilder::new(),
        parse_line,
        utils::first,
    )
    .unwrap()
    .build()
    .expect("Failed to build the grid");

    println!("Part 1: {}", part1(&grid));
    println!("{}\n---", grid);
    println!("Part 2: {}", part2(&grid));
}
