use std::{collections::HashMap, fmt, hash::Hash};

use anyhow::Result;
use itertools::Itertools;
use utils::{Graph, Grid, GridBuilder};

const PATH: char = '.';
const CRYSTAL: char = '#';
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
        writeln!(f, "robots: {:?}", self.robot_positions);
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
    let mut grid_context = context.last_mut().unwrap();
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
    grid_context.grid.add_row(processed_line);
    Ok(())
}

enum DIRECTION {
    Up,
    Down,
    Left,
    Right,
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
        match grid.get_i(row as isize + delta.0, col as isize + delta.1) {
            Ok(PATH | SHELTER) => {
                squares.push(Coord::new(
                    (row as isize + delta.0) as usize,
                    (col as isize + delta.1) as usize,
                ));
            }
            _ => {}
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
            match grid.get(row, col) {
                Ok(c @ (PATH | SHELTER)) => {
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
                _ => {}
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
    robot_positions: &Vec<Coord>,
    shelter_positions: &Vec<Coord>,
) -> usize {
    let mut shelter_distances: Vec<usize> = Vec::new();

    for (robot_pos, shelter_pos) in robot_positions.iter().zip(shelter_positions) {
        let context = graph.dijkstra(
            VisitContext {
                looking_for: *shelter_pos,
                distances: HashMap::new(),
            },
            *robot_pos,
            |ctx, visiting, data| {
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

fn part2(grids: &[GridContext<Grid<char>>]) -> usize {
    let mut grid_distances: Vec<usize> = Vec::new();

    for gc in grids {
        let distance = 1;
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

    println!("{}", grids.iter().format("\n"));

    println!("Part 1: {}", part1(&grids));
    println!("Part 2: {}", part2(&grids));
}
