use anyhow::Result;
use utils::{Grid, GridBuilder};

const OBSTRUCTION: char = '#';
const DAMAGED: char = '.';
const VERTICAL: char = '|';
const HORIZONTAL: char = '-';
const BELOW_AND_RIGHT: char = 'F';
const BELOW_AND_LEFT: char = '7';
const ABOVE_AND_RIGHT: char = 'L';
const ABOVE_AND_LEFT: char = 'J';

fn parse_line(builder: &mut GridBuilder<char>, line: String) -> Result<()> {
    builder.add_row(line.chars())?;
    Ok(())
}

fn get_surrounding(grid: &Grid<char>, row: isize, col: isize) -> (char, char, char, char) {
    let above = grid.get_i(row - 1, col).unwrap_or(HORIZONTAL);
    let left = grid.get_i(row, col - 1).unwrap_or(VERTICAL);
    let right = grid.get_i(row, col + 1).unwrap_or(VERTICAL);
    let below = grid.get_i(row + 1, col).unwrap_or(HORIZONTAL);
    (above, left, right, below)
}

fn replace_with_same(
    to_replace: char,
    canonical: char,
    things_that_should_be_replaced: &[char],
) -> char {
    for thing in things_that_should_be_replaced {
        if to_replace == *thing {
            return canonical;
        }
    }
    to_replace
}

fn replace_surrounding_blocks(
    above: char,
    left: char,
    right: char,
    below: char,
) -> (char, char, char, char) {
    let above = replace_with_same(above, HORIZONTAL, &[ABOVE_AND_RIGHT, ABOVE_AND_LEFT, OBSTRUCTION]);
    let left = replace_with_same(left, VERTICAL, &[BELOW_AND_LEFT, ABOVE_AND_LEFT, OBSTRUCTION]);
    let right = replace_with_same(right, VERTICAL, &[BELOW_AND_RIGHT, ABOVE_AND_RIGHT, OBSTRUCTION]);
    let below = replace_with_same(below, HORIZONTAL, &[BELOW_AND_LEFT, BELOW_AND_RIGHT, OBSTRUCTION]);
    (above, left, right, below)
}

fn replace_surrounding_connections(
    above: char,
    left: char,
    right: char,
    below: char,
) -> (char, char, char, char) {
    let above = replace_with_same(above, VERTICAL, &[BELOW_AND_LEFT, BELOW_AND_RIGHT]);
    let left = replace_with_same(left, HORIZONTAL, &[BELOW_AND_RIGHT, ABOVE_AND_RIGHT]);
    let right = replace_with_same(right, HORIZONTAL, &[BELOW_AND_LEFT, ABOVE_AND_LEFT]);
    let below = replace_with_same(below, VERTICAL, &[ABOVE_AND_LEFT, ABOVE_AND_RIGHT]);
    (above, left, right, below)
}

fn repair_trace(grid: &Grid<char>, row: isize, col: isize) -> Option<char> {
    let stop_now = match grid.get_i(row, col) {
        Ok('.') => false,
        Ok(_) => true,
        Err(_) => true,
    };
    if stop_now {
        return None;
    };

    let (above_orig, left_orig, right_orig, below_orig) = get_surrounding(grid, row, col);

    //Reduce matches...
    //Replace any equivalents of the horizontal or vertical with the horizontal or vertical for connections
    let (above, left, right, below) = replace_surrounding_connections(above_orig, left_orig, right_orig, below_orig);
    // 2 connections can be connected now
    let connections_match = match (above, left, right, below) {
        (VERTICAL, _, _, VERTICAL) => Some(VERTICAL),
        (_, HORIZONTAL, HORIZONTAL, _) => Some(HORIZONTAL),
        (_, _, HORIZONTAL, VERTICAL) => Some(BELOW_AND_RIGHT),
        (_, HORIZONTAL, _, VERTICAL) => Some(BELOW_AND_LEFT),
        (VERTICAL, _, HORIZONTAL, _) => Some(ABOVE_AND_RIGHT),
        (VERTICAL, HORIZONTAL, _, _) => Some(ABOVE_AND_LEFT),
        _ => None
    };
    if connections_match.is_some() {
        return connections_match;
    }

    //Replace any equivalents of the horizontal or vertical with the horizontal or vertical for blockages
    let (above, left, right, below) = replace_surrounding_blocks(above_orig, left_orig, right_orig, below_orig);
    // things that have 2 blockages can now be deduced
    match (above, left, right, below) {
        (_, VERTICAL, VERTICAL, _) => Some(VERTICAL),
        (HORIZONTAL, _, _, HORIZONTAL) => Some(HORIZONTAL),
        (HORIZONTAL, _, VERTICAL, _) => Some(BELOW_AND_LEFT),
        (HORIZONTAL, VERTICAL, _, _) => Some(BELOW_AND_RIGHT),
        (_, VERTICAL, _, HORIZONTAL) => Some(ABOVE_AND_RIGHT),
        (_, _, VERTICAL, HORIZONTAL) => Some(ABOVE_AND_LEFT),
        _ => None,
    }
}

fn calculate_print_time(grid: &Grid<char>) -> usize {
    fn position_factor(row: usize, col: usize) -> usize {
        1 + row + col * 1000
    }

    let mut print_time = 0;
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let base_print_time = match grid.get(row, col) {
                Ok(VERTICAL) => 2,
                Ok(HORIZONTAL) => 3,
                Ok(BELOW_AND_RIGHT) => 5,
                Ok(BELOW_AND_LEFT) => 7,
                Ok(ABOVE_AND_RIGHT) => 11,
                Ok(ABOVE_AND_LEFT) => 13,
                _ => 0,
            };
            print_time += base_print_time * position_factor(row, col);
        }
    }
    print_time
}

fn repair_grid(grid: &Grid<char>) -> Grid<char> {
    let mut grid = grid.clone();
    //Loop through fixing any damaged, do this horizontally and then veritically until we can't fix any more
    loop {
        let mut made_repair = false;
        for row in 0..grid.height() as isize {
            for col in 0..grid.width() as isize {
                if let Some(repaired) = repair_trace(&grid, row, col) {
                    grid.set_i(row, col, repaired).unwrap();
                    made_repair = true;
                    // println!("repaired ({},{}):\n{}\n", row, col, grid);
                }
            }
        }
        if !made_repair {
            break;
        }
    }
    println!("Done repairing:\n{}", grid);
    grid
}

fn part1(grid: &Grid<char>) -> usize {
    let grid = repair_grid(grid);
    calculate_print_time(&grid)
}

fn part2(grid: &Grid<char>) -> usize {
    let grid = repair_grid(grid);




    calculate_print_time(&grid)
}

fn main() {
    let grid = utils::parse_lines(
        "test-input.txt",
        // "test-input-2.txt",
        // "test-input-3.txt",
        // "input.txt",
        GridBuilder::<char>::new(),
        parse_line,
        utils::first,
    )
    .unwrap()
    .build()
    .unwrap();

    println!("{}", grid);
    println!("Part 1: {}", part1(&grid));
    println!("Part 2: {}", part2(&grid));
}
