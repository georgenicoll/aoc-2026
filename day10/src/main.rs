use std::{cmp::Reverse, collections::HashMap, fmt, hash::Hash, mem::swap, time::Instant};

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
    let mut result = Vec::new();

    for delta in SURROUNDING_SQUARES {
        let (new_coords, was_changed) = coords.coords.iter().fold(
            (Vec::<Coord>::new(), false),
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

///Dijkstra adapted
/// Return a map of all of the distances from the start node (won't contain a node if it didn't get visited)
fn dijkstra_multi(grid: &Grid<char>, start: Coords, end: Coords) -> usize {
    //If something isn't found in the priority queue, its walue will be max_value
    let mut unvisited: PriorityQueue<Coords, Reverse<usize>> = PriorityQueue::new();
    //Start gets 0
    unvisited.push(start, Reverse(0));

    //Visit all of the nodes picking the one with the lowest distance each time
    while let Some((current, Reverse(distance))) = unvisited.pop() {
        //calculate all of the new possibilities from this
        let next_locations = get_next_coords(grid, &current);

        for next_location in next_locations {
            if next_location == end {
                return distance + 1;
            }

            let (recorded_distance, exists) =
                if let Some(Reverse(recorded_distance)) = unvisited.get_priority(&next_location) {
                    (*recorded_distance, true)
                } else {
                    (usize::MAX, false)
                };
            let distance_through_current = distance + 1;
            if distance_through_current < recorded_distance {
                if exists {
                    unvisited.change_priority(&next_location, Reverse(distance_through_current));
                } else {
                    unvisited.push(next_location, Reverse(distance_through_current));
                }
            }
        }
    }

    0
}

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn delta(&self) -> &(isize, isize) {
        match self {
            Direction::Up => &(-1,0),
            Direction::Down => &(1,0),
            Direction::Left => &(0,-1),
            Direction::Right => &(0,1),
        }
    }

    const ALL: [Direction; 4] = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Direction::Up => 'U',
            Direction::Down => 'D',
            Direction::Left => 'L',
            Direction::Right => 'R',
        };
        write!(f, "{}", c)
    }
}

struct Steps {
    steps: Vec<Direction>,
    total_height: isize,
    total_width: isize,
    sum_distance: usize,
}

fn is_useless(steps: &[Direction], direction: Direction) -> bool {
    match (steps.last(), direction) {
        (Some(Direction::Up), Direction::Down) => true,
        (Some(Direction::Down), Direction::Up) => true,
        (Some(Direction::Left), Direction::Right) => true,
        (Some(Direction::Right), Direction::Left) => true,
        _ => false,
    }
}

fn check_steps(gc: &GridContext<Grid<char>>, steps: &[Direction]) -> usize {
    let mut sum_distance: usize = 0;
    for (robot_start, shelter_pos) in gc.robot_positions.iter().zip(&gc.shelter_positions) {
        let mut pos = *robot_start;
        for step in steps {
            (pos, _) = try_move(&gc.grid, &pos, step.delta())
        }
        //shelter is always at the bottom right so don't worry about isize shenannigans
        sum_distance += (shelter_pos.row - pos.row) + (shelter_pos.col - pos.col);
    }
    sum_distance
}

const MAX_ITERATIONS: usize = 30;
const MAX_STEPS: usize = 200000;

fn steps_from_str(s: &str) -> Vec<Direction> {
    s.chars().map(|c| match c {
        'U' => Direction::Up,
        'D' => Direction::Down,
        'L' => Direction::Left,
        'R' => Direction::Right,
        _ => panic!("unrecognides: {}", c),
    }).collect_vec()
}

///Search over the moves checking each against the paths, each time
fn search_over_moves(gc: &GridContext<Grid<char>>) -> usize {
    //first calculate the 'bounds'
    let max_height = (gc.grid.height() - 2) as isize; //barrier at top and bottom
    let max_width = ((gc.grid.width() - (gc.robot_positions.len() + 1)) / gc.robot_positions.len()) as isize;

    //prime with an empty steps
    let mut this_steps: Vec<Steps> = Vec::from([ Steps {
        steps: Vec::new(),
        total_height: 0,
        total_width: 0,
        sum_distance: 0,
    } ]);
    let mut next_steps: Vec<Steps> = Vec::new();

    let should_work = check_steps(gc, &steps_from_str("RRRRDLLLLDDDDRRUURRDD"));
    assert_eq!(0, should_work);

    for i in 0..MAX_ITERATIONS {
        for steps in this_steps.drain(..) {
            //Generate next steps from this one
            for direction in Direction::ALL {
                //discard useless directions
                if is_useless(&steps.steps, direction) {
                    continue;
                }

                let delta = direction.delta();
                let next_height = steps.total_height + delta.0;
                let next_width = steps.total_width + delta.1;

                //If this would take us out of bounds, we're not interested in this one
                if next_height < 0
                    || next_height >= max_height
                    || next_width < 0
                    || next_width >= max_width {
                    continue;
                }

                let mut new_steps = Vec::with_capacity(steps.steps.len() + 1);
                new_steps.extend_from_slice(&steps.steps);
                new_steps.push(direction);

                let sum_distance = check_steps(gc, &new_steps);

                if sum_distance == 0 {
                    return i + 1;
                }

                next_steps.push(Steps {
                    steps: new_steps,
                    total_height: next_height,
                    total_width: next_width,
                    sum_distance,
                });
            }
        }

        //only keep a maximum number of next steps...
        next_steps.sort_by(|a, b| a.sum_distance.cmp(&b.sum_distance));
        next_steps.truncate(MAX_STEPS);

        swap(&mut this_steps, &mut next_steps);
    }

    0
}

const MAX_ROBOTS_FOR_DIJKSTRA: usize = 15;

fn part2(grids: &[GridContext<Grid<char>>]) -> usize {
    let mut grid_distances: Vec<usize> = Vec::new();

    for (index, gc) in grids.iter().enumerate() {
        println!("Processing grid {}...", index);
        let start = Instant::now();
        let distance = if gc.robot_positions.len() > MAX_ROBOTS_FOR_DIJKSTRA {
            search_over_moves(gc)
        } else {
            dijkstra_multi(
                &gc.grid,
                Coords { coords: gc.robot_positions.clone() },
                Coords { coords: gc.shelter_positions.clone() },
            )
        };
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
        "test-input.txt",
        //"input.txt",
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

    println!("{}", grids.iter().format("\n"));

    println!("Part 1: {}", part1(&grids));
    println!("Part 2: {}", part2(&grids));
}
