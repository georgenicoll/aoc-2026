use std::collections::HashSet;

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
    let above = replace_with_same(
        above,
        HORIZONTAL,
        &[ABOVE_AND_RIGHT, ABOVE_AND_LEFT, OBSTRUCTION],
    );
    let left = replace_with_same(
        left,
        VERTICAL,
        &[BELOW_AND_LEFT, ABOVE_AND_LEFT, OBSTRUCTION],
    );
    let right = replace_with_same(
        right,
        VERTICAL,
        &[BELOW_AND_RIGHT, ABOVE_AND_RIGHT, OBSTRUCTION],
    );
    let below = replace_with_same(
        below,
        HORIZONTAL,
        &[BELOW_AND_LEFT, BELOW_AND_RIGHT, OBSTRUCTION],
    );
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
    let (above, left, right, below) =
        replace_surrounding_connections(above_orig, left_orig, right_orig, below_orig);
    // 2 connections can be connected now
    let connections_match = match (above, left, right, below) {
        (VERTICAL, _, _, VERTICAL) => Some(VERTICAL),
        (_, HORIZONTAL, HORIZONTAL, _) => Some(HORIZONTAL),
        (_, _, HORIZONTAL, VERTICAL) => Some(BELOW_AND_RIGHT),
        (_, HORIZONTAL, _, VERTICAL) => Some(BELOW_AND_LEFT),
        (VERTICAL, _, HORIZONTAL, _) => Some(ABOVE_AND_RIGHT),
        (VERTICAL, HORIZONTAL, _, _) => Some(ABOVE_AND_LEFT),
        _ => None,
    };
    if connections_match.is_some() {
        return connections_match;
    }

    //Replace any equivalents of the horizontal or vertical with the horizontal or vertical for blockages
    let (above, left, right, below) =
        replace_surrounding_blocks(above_orig, left_orig, right_orig, below_orig);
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
    //Loop through fixing any damaged we can, repeat until we can do no more
    loop {
        let mut made_repair = false;
        for row in 0..grid.height() as isize {
            for col in 0..grid.width() as isize {
                if let Some(repaired) = repair_trace(&grid, row, col) {
                    grid.set_i(row, col, repaired).unwrap();
                    made_repair = true;
                }
            }
        }
        if !made_repair {
            break;
        }
    }
    grid
}

fn part1(grid: &Grid<char>) -> usize {
    let grid = repair_grid(grid);
    calculate_print_time(&grid)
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

type Coord = (isize, isize);

fn get_damaged_cells(grid: &Grid<char>) -> Vec<Coord> {
    let mut result = Vec::new();

    for row in 0..grid.height() as isize {
        for col in 0..grid.width() as isize {
            if let Ok(DAMAGED) = grid.get_i(row, col) {
                result.push((row, col));
            }
        }
    }

    result
}

fn get_connections(grid: &Grid<char>, cell: Coord) -> (Vec<Coord>, HashSet<Coord>) {
    let above = (cell.0 - 1, cell.1);
    let left = (cell.0, cell.1 - 1);
    let right = (cell.0, cell.1 + 1);
    let below = (cell.0 + 1, cell.1);

    let mut incoming_connections = Vec::new();
    let mut possible_connections = HashSet::new();

    match grid.get_i(above.0, above.1) {
        Ok(VERTICAL | BELOW_AND_LEFT | BELOW_AND_RIGHT) => incoming_connections.push(above),
        Ok(DAMAGED) => {
            possible_connections.insert(above);
        }
        _ => {}
    }
    match grid.get_i(left.0, left.1) {
        Ok(HORIZONTAL | BELOW_AND_RIGHT | ABOVE_AND_RIGHT) => incoming_connections.push(left),
        Ok(DAMAGED) => {
            possible_connections.insert(left);
        }
        _ => {}
    }
    match grid.get_i(right.0, right.1) {
        Ok(HORIZONTAL | BELOW_AND_LEFT | ABOVE_AND_LEFT) => incoming_connections.push(right),
        Ok(DAMAGED) => {
            possible_connections.insert(right);
        }
        _ => {}
    }
    match grid.get_i(below.0, below.1) {
        Ok(VERTICAL | ABOVE_AND_LEFT | ABOVE_AND_RIGHT) => incoming_connections.push(below),
        Ok(DAMAGED) => {
            possible_connections.insert(below);
        }
        _ => {}
    }

    (incoming_connections, possible_connections)
}

const UP: Coord = (-1, 0);
const LEFT: Coord = (0, -1);
const RIGHT: Coord = (0, 1);
const DOWN: Coord = (1, 0);

fn calculate_new_direction(grid: &Grid<char>, cell: Coord, from: Coord) -> (isize, isize) {
    match grid.get_i(cell.0, cell.1).ok() {
        Some(VERTICAL) => (cell.0 - from.0, 0),
        Some(HORIZONTAL) => (0, cell.1 - from.1),
        Some(BELOW_AND_LEFT) => {
            if cell.0 < from.0 {
                LEFT
            } else {
                DOWN
            }
        }
        Some(BELOW_AND_RIGHT) => {
            if cell.0 < from.0 {
                RIGHT
            } else {
                DOWN
            }
        }
        Some(ABOVE_AND_RIGHT) => {
            if cell.0 > from.0 {
                RIGHT
            } else {
                UP
            }
        }
        Some(ABOVE_AND_LEFT) => {
            if cell.0 > from.0 {
                LEFT
            } else {
                UP
            }
        }
        _ => panic!("Can't calculate the direction"),
    }
}

fn follow_trace_to_damaged(
    grid: &Grid<char>,
    start_cell: Coord,
    from: Coord,
    expected_circuit_length: usize,
) -> Option<Coord> {
    let mut trace_length = 0;
    let mut current = start_cell;
    let mut from = from;

    while let Ok(cell) = grid.get_i(current.0, current.1) {
        if cell == DAMAGED {
            return Some(current);
        }
        if trace_length >= expected_circuit_length {
            return None;
        }

        let (row_delta, column_delta) = calculate_new_direction(grid, current, from);

        trace_length += 1;
        from = current;
        current = (current.0 + row_delta, current.1 + column_delta);
    }

    None
}

fn deduce_connection_type(cell: Coord, to_1: Coord, to_2: Coord) -> Option<char> {
    let dir_1 = (to_1.0 - cell.0, to_1.1 - cell.1);
    let dir_2 = (to_2.0 - cell.0, to_2.1 - cell.1);

    match (dir_1, dir_2) {
        (UP, DOWN) | (DOWN, UP) => Some(VERTICAL),
        (LEFT, RIGHT) | (RIGHT, LEFT) => Some(HORIZONTAL),
        (UP, LEFT) | (LEFT, UP) => Some(ABOVE_AND_LEFT),
        (UP, RIGHT) | (RIGHT, UP) => Some(ABOVE_AND_RIGHT),
        (DOWN, LEFT) | (LEFT, DOWN) => Some(BELOW_AND_LEFT),
        (DOWN, RIGHT) | (RIGHT, DOWN) => Some(BELOW_AND_RIGHT),
        _ => None,
    }
}

//Look for any short circuits. We detect these by tracing a single known incoming connection and seeing which
//damaged cell it ends up at. If this is one of the possible options, then it would be a short-circuit to connect through it so remove it as an option.
//If we're left with just one remaining option, then we know we must go through that. Add a connection to the remaining lone option.
fn avoid_short_circuits(grid: &mut Grid<char>, cell: Coord, expected_circuit_length: usize) {
    let (incoming_connections, mut possible_connections) = get_connections(grid, cell);

    if incoming_connections.len() == 1 && possible_connections.len() == 2 {
        //Follow the trace until we find a damaged node
        if let Some(damaged) =
            follow_trace_to_damaged(grid, incoming_connections[0], cell, expected_circuit_length)
        {
            possible_connections.remove(&damaged);
        }
        //If we only have 1 remaining then that has to be the direction we should connect to
        if possible_connections.len() == 1
            && let Some(connection_type) = deduce_connection_type(
                cell,
                *possible_connections.iter().next().unwrap(),
                incoming_connections[0],
            )
        {
            grid.set_i(cell.0, cell.1, connection_type).unwrap();
        }
    }
}

fn part2(grid: &Grid<char>) -> usize {
    let mut grid = repair_grid(grid);

    let num_obstructions = count_obstructions(&grid);
    let expected_circuit_length = grid.height() * grid.width() - num_obstructions;

    loop {
        let damaged_cells = get_damaged_cells(&grid);
        if damaged_cells.is_empty() {
            break;
        }

        println!("Damaged: {}", damaged_cells.len());

        for cell in damaged_cells.iter() {
            avoid_short_circuits(&mut grid, *cell, expected_circuit_length);
        }

        grid = repair_grid(&grid);
    }

    calculate_print_time(&grid)
}

fn main() {
    let grid = utils::parse_lines(
        //"test-input.txt",
        // "test-input-2.txt",
        //"test-input-3.txt",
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
