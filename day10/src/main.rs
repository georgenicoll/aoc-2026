use std::{cmp::Reverse, collections::HashMap, fmt, hash::Hash, time::Instant};

use anyhow::Result;
use itertools::Itertools;
use priority_queue::PriorityQueue;
use utils::{Graph, Grid, GridBuilder};

const PATH: char = '.';
// const CRYSTAL: char = '#';
const ROBOT: char = '@';
const SHELTER: char = 'S';

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
struct Coord {
    row: usize,
    col: usize,
}

impl Coord {
    fn new(row: usize, col: usize) -> Coord {
        Coord { row, col }
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({},{})", self.row, self.col)
    }
}

#[derive(Clone)]
struct GridContext<T> {
    grid: T,
    robot_positions: Vec<Coord>,
    shelter_positions: Vec<Coord>,
}

impl<T: fmt::Display> fmt::Display for GridContext<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.grid)?;
        writeln!(f, "robots: {:?}", self.robot_positions)?;
        writeln!(f, "shelters: {:?}", self.shelter_positions)
    }
}

fn parse_line(context: &mut Vec<GridContext<GridBuilder<char>>>, line: String) -> Result<()> {
    if context.is_empty() || line.is_empty() {
        context.push(GridContext {
            grid: GridBuilder::new(),
            robot_positions: Vec::new(),
            shelter_positions: Vec::new(),
        });
    }
    //process the line
    let grid_context = context.last_mut().unwrap();
    let mut processed_line = Vec::new();
    for (index, c) in line.chars().enumerate() {
        match c {
            ROBOT => {
                grid_context
                    .robot_positions
                    .push(Coord::new(grid_context.grid.height(), index));
                processed_line.push(PATH);
            }
            SHELTER => {
                grid_context
                    .shelter_positions
                    .push(Coord::new(grid_context.grid.height(), index));
                processed_line.push(SHELTER);
            }
            _ => {
                processed_line.push(c);
            }
        }
    }
    if !line.is_empty() {
        grid_context.grid.add_row(processed_line)?;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
enum NodeType {
    Path,
    Shelter,
}

#[derive(Clone, Copy)]
struct NodeInfo {
    node_type: NodeType,
}

impl fmt::Display for NodeInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeInfo: {:?}", self.node_type)
    }
}

const SURROUNDING_SQUARES: &[(isize, isize)] = &[
    (-1, 0), //UP
    (1, 0),  //DOWN
    (0, -1), //LEFT
    (0, 1),  //RIGHT
];

fn get_possible_steps(grid: &Grid<char>, row: usize, col: usize) -> Vec<Coord> {
    let mut squares = Vec::new();
    for delta in SURROUNDING_SQUARES {
        if let Ok(PATH | SHELTER) = grid.get_i(row as isize + delta.0, col as isize + delta.1) {
            squares.push(Coord::new(
                (row as isize + delta.0) as usize,
                (col as isize + delta.1) as usize,
            ));
        }
    }
    squares
}

type GraphType = Graph<Coord, NodeInfo, usize>;

fn convert_to_graph(grid: &Grid<char>) -> GraphType {
    let mut graph = Graph::new();
    let mut edges: Vec<(Coord, Coord)> = Vec::new();

    fn get_node_type(c: char) -> NodeType {
        match c {
            PATH => NodeType::Path,
            SHELTER => NodeType::Shelter,
            _ => panic!("Invalid char for conversion to NodeType: {}", c),
        }
    }

    //Add nodes
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            if let Ok(c @ (PATH | SHELTER)) = grid.get(row, col) {
                let coord = Coord::new(row, col);
                graph.add_node(
                    coord,
                    NodeInfo {
                        node_type: get_node_type(c),
                    },
                );
                for square in get_possible_steps(grid, row, col) {
                    edges.push((coord, square));
                }
            }
        }
    }
    //Add edges
    for (from, to) in edges {
        graph.add_directed_edge(from, to).unwrap();
    }

    graph
}

struct VisitContext {
    looking_for: Coord,
    distances: HashMap<Coord, usize>,
}

fn calculate_with_dijkstra(
    graph: &GraphType,
    robot_positions: &[Coord],
    shelter_positions: &[Coord],
) -> usize {
    let mut shelter_distances: Vec<usize> = Vec::new();

    for (robot_pos, shelter_pos) in robot_positions.iter().zip(shelter_positions) {
        let context = graph.dijkstra(
            VisitContext {
                looking_for: *shelter_pos,
                distances: HashMap::new(),
            },
            *robot_pos,
            |ctx, visiting, _data| {
                ctx.distances.insert(visiting.id, visiting.distance);
                visiting.id != ctx.looking_for
            },
        );

        if let Some(distance) = context.distances.get(shelter_pos) {
            shelter_distances.push(*distance);
        }
    }

    shelter_distances.iter().sum()
}

fn part1(grids: &[GridContext<Grid<char>>]) -> usize {
    let mut grid_distances: Vec<usize> = Vec::new();

    for gc in grids {
        let graph = convert_to_graph(&gc.grid);
        // println!("{}", graph);

        grid_distances.push(calculate_with_dijkstra(
            &graph,
            &gc.robot_positions,
            &gc.shelter_positions,
        ));
    }

    grid_distances.iter().product()
}

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone)]
struct Coords {
    coords: Vec<Coord>,
}

///Return the new coord and true, if we can move there,
/// otherwise return the old coord and false
fn try_move(
    grid: &Grid<char>,
    coord: &Coord,
    (delta_row, delta_col): &(isize, isize),
) -> (Coord, bool) {
    let candidate = Coord {
        row: (coord.row as isize + delta_row) as usize,
        col: (coord.col as isize + delta_col) as usize,
    };
    match grid.get(candidate.row, candidate.col) {
        Ok(PATH | SHELTER) => (candidate, true),
        _ => (*coord, false),
    }
}

fn get_next_coords(grid: &Grid<char>, coords: &Coords) -> Vec<Coords> {
    let mut result = Vec::with_capacity(SURROUNDING_SQUARES.len());

    for delta in SURROUNDING_SQUARES {
        let (new_coords, was_changed) = coords.coords.iter().fold(
            (Vec::<Coord>::with_capacity(coords.coords.len()), false),
            |(mut new_coords, changed), old_coord| {
                let (new_coord, was_changed) = try_move(grid, old_coord, delta);
                new_coords.push(new_coord);
                (new_coords, changed || was_changed)
            },
        );
        if was_changed {
            result.push(Coords { coords: new_coords });
        }
    }

    result
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct DistanceAndHeuristic {
    distance: usize,
    heuristic: usize,
}

impl Ord for DistanceAndHeuristic {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.distance + self.heuristic).cmp(&(other.distance + other.heuristic))
    }
}

impl PartialOrd for DistanceAndHeuristic {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn calculate_heuristic(coords: &Coords, distances_to_targets: &Vec<HashMap<Coord, usize>>) -> usize {
    *coords.coords.iter().zip(distances_to_targets).map(|(location, distances)| {
        distances.get(location).unwrap_or(&(usize::MAX - 10000))
    }).max().unwrap()
}

///a star adapted for the multiple robots all being moved at once
/// Return the distance (number of steps) to the end (all robots in their shelters)
fn a_star_multi(grid: &Grid<char>, start: Coords, end: Coords) -> usize {
    //for the heuristic costs we will do the actual didtance from the end...
    //dijkstra for each
    let mut distances_to_targets: Vec<HashMap<Coord, usize>> = Vec::with_capacity(end.coords.len());

    let graph = convert_to_graph(grid);
    for end_coord in &end.coords {
        let distances: HashMap<Coord, usize> = graph.dijkstra(
            HashMap::new(),
            *end_coord,
            |ctx, visiting, _data| {
                ctx.insert(visiting.id, visiting.distance);
                true
            },
        );
        distances_to_targets.push(distances);
    }
    //If something isn't found in the priority queue, its value will be max_value
    let mut unvisited: PriorityQueue<Coords, Reverse<DistanceAndHeuristic>> = PriorityQueue::new();
    //Start gets 0
    let heuristic = calculate_heuristic(&start, &distances_to_targets);
    unvisited.push(start, Reverse(DistanceAndHeuristic { distance: 0, heuristic }));

    //Visit all of the nodes picking the one with the lowest distance each time
    while let Some((current, Reverse(distance_and_heur))) = unvisited.pop() {
        //calculate all of the new possibilities from this
        let next_locations = get_next_coords(grid, &current);

        for next_location in next_locations {
            if next_location == end {
                return distance_and_heur.distance + 1;
            }

            let (recorded_distance_and_heur, exists) =
                if let Some(Reverse(recorded_distance_and_heur)) = unvisited.get_priority(&next_location) {
                    (*recorded_distance_and_heur, true)
                } else {
                    (DistanceAndHeuristic{ distance: usize::MAX, heuristic: 0 }, false)
                };
            let distance_through_current = distance_and_heur.distance + 1;
            if distance_through_current < recorded_distance_and_heur.distance {
                if exists {
                    unvisited.change_priority(&next_location, Reverse(DistanceAndHeuristic { distance: distance_through_current, heuristic: recorded_distance_and_heur.heuristic }));
                } else {
                    let heuristic = calculate_heuristic(&next_location, &distances_to_targets);
                    unvisited.push(next_location, Reverse(DistanceAndHeuristic { distance: distance_through_current, heuristic }));
                }
            }
        }
    }

    0
}

fn part2(grids: &[GridContext<Grid<char>>]) -> usize {
    let mut grid_distances: Vec<usize> = Vec::new();

    for (index, gc) in grids.iter().enumerate() {
        println!("Processing grid {}...", index);
        let start = Instant::now();
        let distance = a_star_multi(
            &gc.grid,
            Coords {
                coords: gc.robot_positions.clone(),
            },
            Coords {
                coords: gc.shelter_positions.clone(),
            },
        );
        println!(
            "Grid {} value: {} (took {:.3?})",
            index,
            distance,
            start.elapsed()
        );
        grid_distances.push(distance);
    }

    grid_distances.iter().product()
}

fn main() {
    let grids = utils::parse_lines(
        //"test-input.txt",
        "input.txt",
        Vec::<GridContext<GridBuilder<char>>>::new(),
        parse_line,
        utils::first,
    )
    .unwrap()
    .into_iter()
    .map(|gc| GridContext {
        grid: gc.grid.build().unwrap(),
        robot_positions: gc.robot_positions,
        shelter_positions: gc.shelter_positions,
    })
    .collect_vec();

    // println!("{}", grids.iter().format("\n"));

    println!("Part 1: {}", part1(&grids));
    println!("Part 2: {}", part2(&grids));
}
