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

fn part1(grid: &Grid<char>) -> usize {
    let mut squares:usize = 0;
    //search for each size of square in the grid - steps is the number we add to the index for a square
    for steps in 1..grid.width().max(grid.height()) {
        //starting at the topleft, search for the square
        for row in 0..(grid.height() - steps) {
            for col in 0..(grid.width() - steps) {
                //top left
                if !is_tree_at(grid, row, col) { continue };
                //top right
                if !is_tree_at(grid, row, col + steps) { continue };
                //bottom left
                if !is_tree_at(grid, row + steps, col) { continue };
                //bottom right
                if !is_tree_at(grid, row + steps, col + steps) { continue };

                squares += 1;
            }
        }
    }
    squares
}

fn part2(grid: &Grid<char>) -> usize {
    let mut squares:usize = 0;
    //search for each size of square in the grid - steps is the number we add to the index for a square
    for steps in 1..grid.width().max(grid.height()) {
        // println!("{}", steps);
        //starting at the topleft, search for the square
        for row in 0..(grid.height() - steps) {
            for col in 0..(grid.width() - steps) {
                //Also account for rotations, we try all rotations that would include this top left (if it's a tree)
                if is_tree_at(grid, row, col) {
                    let max_rotations = (grid.height() - row).max(grid.width() - col);
                    for rotation in 0..max_rotations {
                        //top right
                        if !is_tree_at(grid, row + rotation, col + steps) { continue };
                        //bottom left
                        if !(col >= rotation) ||
                            !is_tree_at(grid, row + steps, col - rotation) { continue };
                        //bottom right
                        if !(col + steps >= rotation) ||
                            !is_tree_at(grid, row + steps + rotation, col + steps - rotation) { continue };

                        squares += 1;
                    }
                }
            }
        }
    }
    squares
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
    ).unwrap().build().expect("Failed to build the grid");

    println!("Part 1: {}", part1(&grid));
    println!("Part 2: {}", part2(&grid));
}
