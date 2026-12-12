use anyhow::{Result, anyhow};
use priority_queue::PriorityQueue;
use std::{cmp::Reverse, collections::HashMap, fmt};

#[derive(Debug, Default)]
pub struct GridBuilder<T> {
    rows: Vec<Vec<T>>,
    width: Option<usize>,
}

impl<T: Clone> GridBuilder<T> {
    pub fn new() -> Self {
        GridBuilder {
            rows: Vec::new(),
            width: None,
        }
    }

    pub fn width(&self) -> Option<usize> {
        self.width
    }

    pub fn height(&self) -> usize {
        self.rows.len()
    }

    /// Adds a row to the grid builder. The row can be any type that implements IntoIterator<Item = T>.
    /// The first row added determines the width of the grid. All subsequent rows must have the
    /// If successful returns the row index just added
    pub fn add_row<I>(&mut self, row: I) -> Result<usize>
    where
        I: IntoIterator<Item = T>,
    {
        let row_vec: Vec<T> = row.into_iter().collect();
        if row_vec.is_empty() {
            return Err(anyhow!("Added rows must not be empty"));
        }
        if let Some(width) = self.width {
            if row_vec.len() != width {
                return Err(anyhow!(
                    "All rows must have the same length. Expected {}, got {}",
                    width,
                    row_vec.len()
                ));
            }
        } else {
            self.width = Some(row_vec.len());
        }
        self.rows.push(row_vec);
        Ok(self.height() - 1)
    }

    pub fn build(self) -> Result<Grid<T>> {
        let width = self
            .width
            .ok_or_else(|| anyhow!("No non-empty rows have been added to the grid"))?;
        let height = self.rows.len();
        let data: Vec<T> = self.rows.into_iter().flatten().collect();

        Ok(Grid {
            width,
            height,
            data,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

impl<T> Grid<T> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn flat_index(&self, row: usize, col: usize) -> usize {
        row * self.width + col
    }

    pub fn in_bounds(&self, row: usize, col: usize) -> bool {
        !(row >= self.height || col >= self.width)
    }

    pub fn in_bounds_t(&self, (row, col): (usize, usize)) -> bool {
        self.in_bounds(row, col)
    }

    pub fn in_bounds_i(&self, row: isize, col: isize) -> bool {
        !(row < 0 || col < 0) && self.in_bounds(row as usize, col as usize)
    }

    pub fn in_bounds_it(&self, (row, col): (isize, isize)) -> bool {
        self.in_bounds_i(row, col)
    }

    /// Checks that the row and column indices are within the bounds of the grid.
    /// Returns the linear index corresponding to the (row, col) position if valid.
    /// Otherwise, returns an error indicating that the indices are out of bounds.
    fn check_bounds(&self, row: usize, col: usize) -> Result<usize> {
        if !self.in_bounds(row, col) {
            Err(anyhow!("Index out of bounds: ({}, {})", row, col))
        } else {
            Ok(self.flat_index(row, col))
        }
    }

    /// Checks the bounds for isize indices, converting them to usize if valid.
    /// Convenience method to allow for negative indexing checks.
    fn check_bounds_i(&self, row: isize, col: isize) -> Result<usize> {
        if !self.in_bounds_i(row, col) {
            return Err(anyhow!("Index out of bounds: ({}, {})", row, col));
        }
        self.check_bounds(row as usize, col as usize)
    }

    pub fn to_string_with_item_format<F>(&self, item_format: F) -> String
    where
        F: Fn(&T) -> String,
    {
        let mut out = String::new();
        for row in 0..self.height {
            for col in 0..self.width {
                out.push_str(&item_format(&self.data[self.flat_index(row, col)]));
                if col < self.width - 1 {
                    out.push(' ');
                }
            }
            out.push('\n');
        }
        out
    }
}

impl<T: Clone> Grid<T> {
    pub fn get(&self, row: usize, col: usize) -> Result<T> {
        self.check_bounds(row, col)
            .map(|index| self.data[index].clone())
    }

    pub fn get_t(&self, (row, col): (usize, usize)) -> Result<T> {
        self.get(row, col)
    }

    pub fn get_i(&self, row: isize, col: isize) -> Result<T> {
        self.check_bounds_i(row, col)
            .map(|index| self.data[index].clone())
    }

    pub fn get_it(&self, (row, col): (isize, isize)) -> Result<T> {
        self.get_i(row, col)
    }

    pub fn set(&mut self, row: usize, col: usize, value: T) -> Result<()> {
        self.check_bounds(row, col)
            .map(|index| self.data[index] = value)
    }

    pub fn set_t(&mut self, (row, col): (usize, usize), value: T) -> Result<()> {
        self.set(row, col, value)
    }

    pub fn set_i(&mut self, row: isize, col: isize, value: T) -> Result<()> {
        self.check_bounds_i(row, col)
            .map(|index| self.data[index] = value)
    }

    pub fn set_it(&mut self, (row, col): (isize, isize), value: T) -> Result<()> {
        self.set_i(row, col, value)
    }

    pub fn row(&self, row: usize) -> &[T] {
        let row_start = row * self.width;
        &self.data[row_start..row_start+self.width]
    }

    pub fn empty_copy(&self, empty_value: &T) -> Self {
        let mut new_data = Vec::new();
        new_data.resize(self.data.len(), empty_value.clone());
        Grid {
            data: new_data,
            height: self.height,
            width: self.width,
        }
    }
}

impl<T: fmt::Display> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.height {
            for col in 0..self.width {
                write!(f, "{}", self.data[self.flat_index(row, col)])?;
                if col < self.width - 1 {
                    write!(f, "")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

const SURROUNDING_SQUARES: &[(isize, isize)] = &[
    (-1, 0), //UP
    (1, 0),  //DOWN
    (0, -1), //LEFT
    (0, 1),  //RIGHT
];

type AllowedFunc<T> = fn (&T) -> bool;

///Return the new coord and true, if we can move there,
/// otherwise return the old coord and false
fn try_move<T: Clone>(
    grid: &Grid<T>,
    allowed_func: AllowedFunc<T>,
    (row, col): &(usize, usize),
    (delta_row, delta_col): &(isize, isize),
) -> Option<(usize, usize)> {
    let candidate = (
        *row as isize + delta_row,
        *col as isize + delta_col,
    );
    match grid.get_i(candidate.0, candidate.1) {
        Ok(something) if allowed_func(&something) => Some((candidate.0 as usize, candidate.1 as usize)),
        _ => None,
    }
}

fn get_next_coords<T: Clone>(grid: &Grid<T>, allowed_func: AllowedFunc<T>, row_col: &(usize, usize)) -> Vec<(usize, usize)> {
    let mut result = Vec::new();

    for delta in SURROUNDING_SQUARES {
        if let Some((new_row, new_col)) = try_move(grid, allowed_func, row_col, delta) {
            result.push((new_row, new_col));
        }
    }

    result
}

///Dijkstra adapted
/// Return a map of all of the distances from the start node (won't contain a node if it didn't get visited)
pub fn dijkstra<T: Clone>(
    grid: &Grid<T>,
    allowed_func: AllowedFunc<T>,
    (start_row, start_col): (usize, usize),
) -> HashMap<(usize, usize), usize> {
    let mut distances = HashMap::new();
    distances.insert((start_row, start_col), 0);
    //If something isn't found in the priority queue, its walue will be max_value
    let mut unvisited: PriorityQueue<(usize, usize), Reverse<usize>> = PriorityQueue::new();
    //populate unvisited
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            if let Ok(thing) = grid.get(row, col) && allowed_func(&thing) {
                unvisited.push((row, col), Reverse(usize::MAX));
            }
        }
    }
    //Start gets 0
    unvisited.change_priority(&(start_row, start_col), Reverse(0));

    //Visit all of the nodes picking the one with the lowest distance each time
    while let Some((current, Reverse(distance))) = unvisited.pop() {
        if distance == usize::MAX {
            //unreachable - we can stop, we've added all of the nodes we can reach
            break;
        }
        //calculate all of the new possibilities from this
        let next_locations = get_next_coords(grid, allowed_func, &current);

        for next_location in next_locations {
            //If we haven't yet visited this one and it's distance to get here is less than what we already have then update to this distance
            if let Some(Reverse(recorded_distance)) = unvisited.get_priority(&next_location) {
                let distance_through_current = distance + 1;
                if distance_through_current < *recorded_distance {
                    unvisited.change_priority(&next_location, Reverse(distance_through_current));
                    distances.insert(next_location, distance_through_current);
                }
            }
        }
    }

    distances
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_grid_builder_is_empty() {
        let builder: GridBuilder<String> = GridBuilder::new();

        assert_eq!(builder.width(), None);
        assert_eq!(builder.height(), 0);
    }

    #[test]
    fn build_when_no_rows_added_errors() {
        let builder: GridBuilder<String> = GridBuilder::new();
        let result = builder.build().unwrap_err();
        assert_eq!(
            result.to_string(),
            "No non-empty rows have been added to the grid"
        );
    }

    #[test]
    fn add_row_empty_row_errors() {
        let mut builder: GridBuilder<String> = GridBuilder::new();
        let result = builder.add_row(vec![]).unwrap_err();
        assert_eq!(result.to_string(), "Added rows must not be empty");
    }

    #[test]
    fn add_row_different_length_row_errors() {
        let mut builder = GridBuilder::new();
        assert_eq!(builder.add_row(vec![1, 2]).unwrap(), 0);
        let result = builder.add_row(vec![3]).unwrap_err();
        assert_eq!(
            result.to_string(),
            "All rows must have the same length. Expected 2, got 1"
        );
    }

    #[test]
    fn basic_grid_usage() {
        let mut builder = GridBuilder::new();
        assert_eq!(builder.add_row(["00", "01"]).unwrap(), 0);
        assert_eq!(builder.add_row(["10", "11"]).unwrap(), 1);
        assert_eq!(builder.add_row(["20", "21"]).unwrap(), 2);

        let grid = builder.build().expect("Failed to build grid");
        assert_eq!(grid.height(), 3);
        assert_eq!(grid.width(), 2);
        assert_eq!(grid.get(0, 0).unwrap(), "00");
        assert_eq!(grid.get_t((0, 1)).unwrap(), "01");
        assert_eq!(grid.get(1, 0).unwrap(), "10");
        assert_eq!(grid.get(1, 1).unwrap(), "11");
        assert_eq!(grid.get_i(2isize, 0isize).unwrap(), "20");
        assert_eq!(grid.get_it((2isize, 1isize)).unwrap(), "21");
    }

    #[test]
    fn mutable_grid_usage() {
        let mut builder = GridBuilder::new();
        builder.add_row([1, 2]).unwrap();
        builder.add_row([3, 4]).unwrap();
        builder.add_row([5, 6]).unwrap();

        let mut grid = builder.build().expect("Failed to build grid");
        grid.set(0, 1, 12).unwrap();
        grid.set_t((1, 0), 13).unwrap();
        grid.set_i(2isize, 0isize, 15).unwrap();
        grid.set_it((2, 1), 16).unwrap();
        assert_eq!(grid.get(0, 0).unwrap(), 1);
        assert_eq!(grid.get(0, 1).unwrap(), 12);
        assert_eq!(grid.get(1, 0).unwrap(), 13);
        assert_eq!(grid.get(1, 1).unwrap(), 4);
        assert_eq!(grid.get(2, 0).unwrap(), 15);
        assert_eq!(grid.get(2, 1).unwrap(), 16);
    }
}
