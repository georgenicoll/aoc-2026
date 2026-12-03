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

        //top left
        if is_tree_at(grid, row, col) {
            let max_rotations = (grid.height() - row).max(grid.width() - col);
            for rotation in 0..max_rotations {
                //top right
                if is_tree_at(grid, row + rotation, col + steps) &&
                    //bottom left
                    (col >= rotation) && is_tree_at(grid, row + steps, col - rotation) &&
                    //bottom right
                    (col + steps >= rotation) && is_tree_at(grid, row + steps + rotation, col + steps - rotation)
                {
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
        // "test-input-5-rot.txt",
        // "test-input-30.txt",
        // "test-input-196-rot.txt",
        "input.txt",
        GridBuilder::new(),
        parse_line,
        utils::first,
    )
    .unwrap()
    .build()
    .expect("Failed to build the grid");

    println!("Part 1: {}", part1(&grid));
    println!("Part 2: {}", part2(&grid));
}
