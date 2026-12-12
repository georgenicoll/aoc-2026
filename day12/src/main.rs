use std::{collections::HashMap, fmt, sync::LazyLock};

use anyhow::Result;
use regex::Regex;
use utils::{Graph, Grid, GridBuilder, dijkstra};

struct Room<T> {
    name: char,
    recursive: T,
    mundane: T,
}

impl <T: fmt::Display> fmt::Display for Room<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Room \"{}\"", self.name)?;
        writeln!(f)?;
        writeln!(f, "{}", self.recursive)?;
        writeln!(f, "{}", self.mundane)
    }
}

// const WALL: char = '#';
const PATH: char = '.';
const RIGHT_EDGE: char = 'X';

static ROOM_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"Room "(?<name>[^"]+)":"#).unwrap());

fn parse_line(context: &mut Vec<Room<Option<GridBuilder<char>>>>, line: String) -> Result<()> {
    if let Some(cap) = ROOM_REGEX.captures(&line) {
        context.push(Room {
            name: cap["name"].chars().nth(0).unwrap(),
            recursive: None,
            mundane: None,
        });
        return Ok(())
    }

    let room = context.last_mut().unwrap();
    if let Some(builder) = room.mundane.as_mut() {
        if !line.is_empty() {
            builder.add_row(line.chars())?;
        }
        return Ok(())
    }

    if let Some(builder) = room.recursive.as_mut() {
        if line.is_empty() {
            room.mundane = Some(GridBuilder::new());
        } else {
            builder.add_row(line.chars())?;
        }
        return Ok(())
    } else {
        room.recursive = Some(GridBuilder::new());
    }

    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Side {
    Top,
    Left,
    Right,
    Bottom
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Side::Top => "Top",
            Side::Left => "Left",
            Side::Right => "Right",
            Side::Bottom => "Bottom",
        };
        write!(f, "{}", s)
    }
}

#[derive(Clone, Copy, Debug)]
struct Edge {
    start_side: Side,
    end_side: Side,
    weight: usize,
}

type GridType = Grid<char>;
type RoomType = Room<GridType>;
type RoomsEdges = HashMap<char, HashMap<(Side,Side), Edge>>;

fn calculate_mundane_edges(rooms: &HashMap<char, RoomType>) -> RoomsEdges {
    let mut room_edges: RoomsEdges = HashMap::new();

    for (_, room) in rooms {
        let middle_row = room.mundane.height() / 2;
        let middle_col = room.mundane.width() / 2;

        let top = (0, middle_row);
        let left = (middle_row, 0);
        let right = (middle_row, room.mundane.width() - 1);
        let bottom = (room.mundane.height() - 1, middle_col);

        let coord_to_side: HashMap<(usize, usize), Side> = HashMap::from([
            (top, Side::Top),
            (left, Side::Left),
            (right, Side::Right),
            (bottom, Side::Bottom)
        ]);

        let mut edges = HashMap::new();

        for (start_side, coord) in &[(Side::Top, &top), (Side::Left, &left), (Side::Right, &right), (Side::Bottom, &bottom)] {
            let distances = dijkstra(&room.mundane, |c| *c == PATH, **coord);

            for (coord, end_side) in &coord_to_side {
                if let Some(distance) = distances.get(coord) && *distance > 0 {
                    edges.insert((*start_side, *end_side), Edge { start_side: *start_side, end_side: *end_side, weight: *distance });
                }
            }
        }

        // println!("{}", room.mundane);
        // println!("{:?}", edges);

        room_edges.insert(room.name, edges);
    }

    room_edges
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
struct CoordAndSide(usize, usize, Side);

impl std::fmt::Display for CoordAndSide {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.0, self.1, self.2)
    }
}

type GraphType = Graph<CoordAndSide, char, usize>;

const WEIGHT_ADJUSTMENT: usize = 1; //we also need to step onto the initial cell

fn create_graph(grid: &GridType, room_edges: &RoomsEdges) -> GraphType {
    let mut graph = GraphType::new();
    //first pass create the nodes plus an additional right edge set of nodes - a node is a
    //Top or Left door into the square
    for row in 0..grid.height() + 1 {
        for col in 0..grid.width() + 1 {
            let name = grid.get(row, col).unwrap_or(RIGHT_EDGE);
            //We don't need the Top on the top row but we'll add anyway - it'll be a dead end
            graph.add_node(CoordAndSide(row, col, Side::Top), name);
            graph.add_node(CoordAndSide(row, col, Side::Left), name);
        }
    }
    //second pass connect them up
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let name = grid.get(row, col).unwrap();
            let edges = room_edges.get(&name).unwrap();
            //connect top to where it needs to connect
            if row < grid.height() - 1 {
                for (end_side, delta, side_on_self, side_on_destination, ) in &[
                    (Side::Left, (0, 0), Some(Side::Left), None),
                    (Side::Bottom, (1, 0), None, Some(Side::Top)),
                    (Side::Right, (0, 1), None, Some(Side::Left)),
                ] {
                    if let Some(edge) = edges.get(&(Side::Top, *end_side)) {
                        if let Some(side) = side_on_self {
                            graph.add_edge_with_weight(
                                CoordAndSide(row, col, Side::Top),
                                CoordAndSide(row, col, *side),
                                edge.weight + WEIGHT_ADJUSTMENT,
                            ).unwrap();
                        }
                        if let Some(side) = side_on_destination {
                            let connection_row = row + delta.0;
                            let connection_column = col as isize + delta.1;
                            if connection_column >= 0 {
                                graph.add_edge_with_weight(
                                    CoordAndSide(row, col, Side::Top),
                                    CoordAndSide(connection_row, connection_column as usize, *side),
                                    edge.weight + WEIGHT_ADJUSTMENT
                                ).unwrap();
                            }
                        }
                    }
                }
            }
            //connect bottom to where it needs to connect
            if row < grid.height() - 1 {
                for (end_side, delta, side_on_self, side_on_destination, ) in &[
                    (Side::Left, (0, 0), Some(Side::Left), None),
                    (Side::Top, (0, 0), Some(Side::Top), None),
                    (Side::Right, (0, 1), None, Some(Side::Left)),
                ] {
                    if let Some(edge) = edges.get(&(Side::Bottom, *end_side)) {
                        if let Some(side) = side_on_self {
                            graph.add_edge_with_weight(
                                CoordAndSide(row + 1, col, Side::Top),
                                CoordAndSide(row, col, *side),
                                edge.weight + WEIGHT_ADJUSTMENT,
                            ).unwrap();
                        }
                        if let Some(side) = side_on_destination {
                            let connection_row = row + delta.0;
                            let connection_column = col as isize + delta.1;
                            if connection_column >= 0 {
                                graph.add_edge_with_weight(
                                    CoordAndSide(row + 1, col, Side::Top),
                                    CoordAndSide(connection_row, connection_column as usize, *side),
                                    edge.weight + WEIGHT_ADJUSTMENT
                                ).unwrap();
                            }
                        }
                    }
                }
            }
            //connect left to where it needs to connect
            for (end_side, delta, side_on_self, side_on_destination) in &[
                (Side::Top, (-1, 0), Some(Side::Top), None),
                (Side::Bottom, (1, 0), None, Some(Side::Top)),
                (Side::Right, (0, 1), None, Some(Side::Left))
            ] {
                if let Some(edge) = edges.get(&(Side::Left, *end_side)) {
                    if let Some(side) = side_on_self && row > 0 {
                        graph.add_edge_with_weight(
                            CoordAndSide(row, col, Side::Left),
                            CoordAndSide(row, col, *side),
                            edge.weight + WEIGHT_ADJUSTMENT,
                        ).unwrap();
                    }
                    if let Some(side) = side_on_destination {
                        let connection_row = row as isize + delta.0;
                        let connection_column = col + delta.1;
                        if connection_row >= 0 && connection_row < grid.height() as isize {
                            graph.add_edge_with_weight(
                                CoordAndSide(row, col, Side::Left),
                                CoordAndSide(connection_row as usize, connection_column, *side),
                                edge.weight + WEIGHT_ADJUSTMENT
                            ).unwrap();
                        }
                    }
                }
            }
        }
    }

    graph
}

fn calculate_minimum_steps(height: usize, graph: &GraphType) -> usize {
    let mut min_result = usize::MAX;
    for i in 0..height {
        // println!("===");
        let result: Option<usize> = graph.dijkstra(None, CoordAndSide(i, 0, Side::Left), |ctx, visit, name| {
            // println!("Visting {} ({}): from {:?}, distance {}", visit.id, name, visit.from, visit.distance);
            if RIGHT_EDGE == *name {
                ctx.replace(visit.distance);
                false
            } else {
                true
            }
        });
        min_result = min_result.min(result.unwrap_or(usize::MAX));
    }
    min_result - WEIGHT_ADJUSTMENT //The initial step onto the first square should not count
}

fn 



const NUM_EXPANSIONS: usize = 8;

fn solve(rooms: &HashMap<char, RoomType>, name: char, level: usize) -> usize {
    //final level
    if level == 0 {

    } else {

    }
}

fn part1(rooms: &HashMap<char, RoomType>) -> usize {
    solve(
        rooms,
        'T',
        NUM_EXPANSIONS + 1, //8 plus final mundane level
    );
}

fn part2(_rooms: &HashMap<char, RoomType>) -> usize {
    0
}


fn main() {
    let rooms: HashMap<char, RoomType> = utils::parse_lines(
        "test-input.txt",
        Vec::new(),
        parse_line,
        utils::first,
    ).unwrap().into_iter().map(|r| {
        Room {
            name: r.name,
            recursive: r.recursive.unwrap().build().unwrap(),
            mundane: r.mundane.unwrap().build().unwrap(),
        }
    }).map(|r| (r.name, r)).collect();

    println!("Part 1: {}", part1(&rooms));
    println!("Part 2: {}", part2(&rooms));
}
