use std::collections::{BTreeSet, HashSet, VecDeque};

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
    // println!("Done repairing:\n{}", grid);
    grid
}

fn part1(grid: &Grid<char>) -> usize {
    let grid = repair_grid(grid);
    calculate_print_time(&grid)
}

fn find_first_damaged(grid: &Grid<char>) -> Option<(isize, isize)> {
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let cell = grid.get(row, col).unwrap();
            if cell == DAMAGED {
                return Some((row as isize, col as isize));
            }
        }
    }
    None
}

fn count_obstructions(grid: &Grid<char>) -> usize {
    let mut num = 0;
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let cell = grid.get(row, col).unwrap();
            if cell == OBSTRUCTION {
                num += 1;
            }
        }
    }
    num
}

fn count_damaged(grid: &Grid<char>) -> usize {
    let mut num = 0;
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let cell = grid.get(row, col).unwrap();
            if cell == DAMAGED {
                num += 1;
            }
        }
    }
    num
}

type Coord = (isize, isize);

struct Choices {
    coord: Coord,
    remaining_choices: Vec<(char, Coord)>,
}

fn calculate_choices(cell: char, row: isize, col: isize, from: Option<Coord>) -> Vec<(char, Coord)> {
    let from_row = from.map(|f| f.0);
    let from_col = from.map(|f| f.1);

    let mut result = Vec::new();

    match cell {
        VERTICAL => {
            if row == from_row.unwrap_or(row - 1) + 1 { result.push((cell, (row + 1, col))); }
            if row == from_row.unwrap_or(row + 1) - 1 { result.push((cell, (row - 1, col))); }
        },
        HORIZONTAL => {
            if col == from_col.unwrap_or(col - 1) + 1 { result.push((cell, (row, col + 1))); }
            if col == from_col.unwrap_or(col + 1) - 1 { result.push((cell, (row, col - 1))); }
        },
        BELOW_AND_RIGHT => {
            if row == from_row.unwrap_or(row + 1) - 1 { result.push((cell, (row, col + 1))); }
            if col == from_col.unwrap_or(col + 1) - 1 { result.push((cell, (row + 1, col))); }
        },
        BELOW_AND_LEFT => {
            if row == from_row.unwrap_or(row + 1) - 1 { result.push((cell, (row, col - 1))); }
            if col == from_col.unwrap_or(col - 1) + 1 { result.push((cell, (row + 1, col))); }
        },
        ABOVE_AND_RIGHT => {
            if row == from_row.unwrap_or(row - 1) + 1 { result.push((cell, (row, col + 1))); }
            if col == from_col.unwrap_or(col + 1) - 1 { result.push((cell, (row - 1, col))); }
        },
        ABOVE_AND_LEFT => {
            if row == from_row.unwrap_or(row - 1) + 1 { result.push((cell, (row, col - 1))); }
            if col == from_col.unwrap_or(col - 1) + 1 { result.push((cell, (row - 1, col))); }
        },
        _ => panic!("Shouldn't be calculating on a {}", cell)
    }

    result
}

///Look at this cell and calculate the choices from it (not we only worry about damaged cells)
fn create_choices(grid: &Grid<char>, (row, col): Coord, from: Option<Coord>) -> Option<Choices> {
    let cell = grid.get_i(row, col).unwrap();

    if cell != DAMAGED {
        //Only allowed to navigate to another damaged
        return None;
    }

    //If we can repair directly, then use the repair
    if let Some(repair) = repair_trace(grid, row, col) {
        return Some(Choices { coord: (row, col), remaining_choices: calculate_choices(repair, row, col, from) })
    }

    //work out where we can get to from this cell
    let (above, left, right, below) = get_surrounding(grid, row, col);
    let (above, left, right, below) = replace_surrounding_connections(above, left, right, below);

    let mut choices = Vec::new();

    if above == VERTICAL && below == DAMAGED {
        choices.push((VERTICAL, (row + 1, col)));
    }
    if above == DAMAGED && below == VERTICAL {
        choices.push((VERTICAL, (row - 1, col)));
    }

    if left == HORIZONTAL && right == DAMAGED {
        choices.push((HORIZONTAL, (row, col + 1)));
    }
    if left == DAMAGED && right == HORIZONTAL {
        choices.push((HORIZONTAL, (row, col - 1)));
    }

    if below == VERTICAL && right == DAMAGED {
        choices.push((BELOW_AND_RIGHT, (row, col + 1)));
    }
    if below == DAMAGED && right == HORIZONTAL {
        choices.push((BELOW_AND_RIGHT, (row + 1, col)));
    }
    if below == VERTICAL && left == DAMAGED {
        choices.push((BELOW_AND_LEFT, (row, col - 1)));
    }
    if below == DAMAGED && left == HORIZONTAL {
        choices.push((BELOW_AND_LEFT, (row + 1, col)));
    }

    if above == VERTICAL && right == DAMAGED {
        choices.push((ABOVE_AND_RIGHT, (row, col + 1)));
    }
    if above == DAMAGED && right == HORIZONTAL {
        choices.push((ABOVE_AND_RIGHT, (row - 1, col)));
    }
    if above == VERTICAL && left == DAMAGED {
        choices.push((ABOVE_AND_LEFT, (row, col - 1)));
    }
    if above == DAMAGED && left == HORIZONTAL {
        choices.push((ABOVE_AND_LEFT, (row - 1, col)));
    }

    Some(Choices { coord: (row, col), remaining_choices: choices })
}

fn get_damaged(grid: &Grid<char>, (row, col): Coord) -> Option<Coord> {
    match grid.get_i(row, col) {
        Ok(DAMAGED) => Some((row, col)),
        _ => None
    }
}

fn find_surrounding_damaged(grid: &Grid<char>, (row, col): Coord) -> Vec<Coord> {
    fn add_damaged(grid: &Grid<char>, result: &mut Vec<Coord>, row: isize, col: isize) {
        if let Some(coord) = get_damaged(grid, (row, col)) {
            result.push(coord);
        }
    }
    let mut damaged = Vec::new();
    add_damaged(grid,&mut damaged, row - 1, col);
    add_damaged(grid,&mut damaged, row, col - 1);
    add_damaged(grid,&mut damaged, row, col + 1);
    add_damaged(grid,&mut damaged, row + 1, col);
    damaged
}

fn populate_damaged_group(grid: &Grid<char>, start_row: isize, start_col: isize) -> HashSet<Coord> {
    //find all of the connected damaged - we will need to populate all of these
    let mut damaged_cells: HashSet<Coord> = HashSet::new();

    let mut queue: VecDeque<Coord> = VecDeque::from([(start_row, start_col)]);
    while let Some(coord) = queue.pop_front() {
        damaged_cells.insert(coord);

        for coord in find_surrounding_damaged(grid, coord) {
            if !damaged_cells.contains(&coord) {
                queue.push_back(coord);
            }
        }
    }

    damaged_cells
}

fn repair_damaged_cells(grid: &mut Grid<char>, damaged_cells: &HashSet<Coord>) {
    //We'll do a dfs search through the grid trying to put a connection in each point where we find a damaged, when we reach a dead end, we track back
    //we'll populate and de-populate the grid as we do it.
    let mut remaining: BTreeSet<Coord> = damaged_cells.iter().cloned().collect();

    let (start_row, start_col) = remaining.iter().next().unwrap().clone();
    let mut search: Vec<Choices> = vec![create_choices(&grid, (start_row, start_col), None).unwrap()];

    while let Some(choice) = search.last_mut() {
        let (row, col) = choice.coord;
        //if we don't have any remaining choices in this one reverse and try the one above
        if choice.remaining_choices.is_empty() {
            grid.set_i(row, col, DAMAGED).unwrap();
            println!("Dead End ({},{}):\n{}", row, col, grid);
            remaining.insert((row, col));
            search.pop().unwrap();
            continue;
        }
        //next connection choice
        let (connection_choice, (next_row, next_col)) = choice.remaining_choices.pop().unwrap();
        grid.set_i(row, col, connection_choice).unwrap();
        println!("Updating ({},{}):\n{}", row, col, grid);
        remaining.remove(&choice.coord);

        //If we visited all of the damaged cells, we are done
        if remaining.is_empty() {
            break;
        }

        //only add if it's' in the remaining, if not get the next remaining and process from there
        let (next, from) = if remaining.contains(&(next_row, next_col)) {
            (Some((next_row, next_col)), Some(choice.coord))
        } else {
            (remaining.iter().next().cloned(), None)
        };
        if let Some((next_row, next_col)) = next {
            if let Some(next_choice) = create_choices(&grid, (next_row, next_col), from) {
                search.push(next_choice);
            }
        }
    }


}

fn part2(grid: &Grid<char>) -> usize {
    let mut grid = repair_grid(grid);
    println!("{}", grid);

    //for each group of connected damaged traces - we need to fill all of them
    while let Some((row, col)) = find_first_damaged(&grid) {
        let damaged_cells = populate_damaged_group(&grid, row, col);
        println!("Found {} damaged cells in the next group: {:?}", damaged_cells.len(), damaged_cells);

        repair_damaged_cells(&mut grid, &damaged_cells);
    }

    calculate_print_time(&grid)
}

fn main() {
    let grid = utils::parse_lines(
        //"test-input.txt",
        // "test-input-2.txt",
        // "test-input-3.txt",
        "input.txt",
        GridBuilder::<char>::new(),
        parse_line,
        utils::first,
    )
    .unwrap()
    .build()
    .unwrap();

    println!("Part 1: {}", part1(&grid));
    println!("Part 2: {}", part2(&grid));
}
