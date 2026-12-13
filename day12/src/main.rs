use std::{collections::HashMap, fmt, rc::Rc, sync::LazyLock};

use anyhow::Result;
use regex::Regex;
use utils::{Graph, Grid, GridBuilder};

struct Room<T> {
    name: char,
    recursive: T,
    mundane: T,
}

impl<T: fmt::Display> fmt::Display for Room<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Room \"{}\"", self.name)?;
        writeln!(f)?;
        writeln!(f, "{}", self.recursive)?;
        writeln!(f, "{}", self.mundane)
    }
}

// const WALL: char = '#';
const PATH: char = '.';

static ROOM_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"Room "(?<name>[^"]+)":"#).unwrap());

fn parse_line(context: &mut Vec<Room<Option<GridBuilder<char>>>>, line: String) -> Result<()> {
    if let Some(cap) = ROOM_REGEX.captures(&line) {
        context.push(Room {
            name: cap["name"].chars().next().unwrap(),
            recursive: None,
            mundane: None,
        });
        return Ok(());
    }

    let room = context.last_mut().unwrap();
    if let Some(builder) = room.mundane.as_mut() {
        if !line.is_empty() {
            builder.add_row(line.chars())?;
        }
        return Ok(());
    }

    if let Some(builder) = room.recursive.as_mut() {
        if line.is_empty() {
            room.mundane = Some(GridBuilder::new());
        } else {
            builder.add_row(line.chars())?;
        }
        return Ok(());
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
    Bottom,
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

type GridType = Grid<char>;
type RoomType = Room<GridType>;
type Rooms = HashMap<char, RoomType>;
type Edges = HashMap<(Side, Side), usize>;
type Cache = HashMap<(char, usize), Rc<Edges>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct RowColAndSide(usize, usize, Side);

impl fmt::Display for RowColAndSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({},{},{})", self.0, self.1, self.2)
    }
}

type GraphType = Graph<RowColAndSide, char, usize>;

fn create_nodes(grid: &GridType, graph: &mut GraphType, node_filter: fn(char) -> bool) {
    //Add all nodes that match the filter
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let name = grid.get(row, col).unwrap();
            if !node_filter(name) {
                continue;
            }
            for side in &[Side::Top, Side::Left] {
                graph.add_node(RowColAndSide(row, col, *side), name);
            }
            if row == grid.height() - 1 {
                graph.add_node(RowColAndSide(row, col, Side::Bottom), name);
            }
            if col == grid.width() - 1 {
                graph.add_node(RowColAndSide(row, col, Side::Right), name);
            }
        }
    }
}

///Builds a graph, filtering nodes using the node_filter and getting the edges for each node by calling
/// the node_edges_function
/// Once built, runs dijkstra on the graph to work out the distances from Top, Left and Bottom to the
/// other exits/entrances - returns those as Edges
fn calculate_paths_using_dijkstra<F>(
    grid: &GridType,
    node_filter: fn(char) -> bool,
    mut node_edges_function: F,
) -> Rc<Edges>
where
    F: FnMut((usize, usize), char) -> Rc<Edges>,
{
    let mut graph = GraphType::new();

    //Add nodes matching the filter
    create_nodes(grid, &mut graph, node_filter);
    //Add all edges - bottom is just the top of the next row and right is just the left of the next column
    //(except at the bottom row and far right column)
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let name = grid.get(row, col).unwrap();

            if !node_filter(name) {
                continue;
            }

            let room_edges = node_edges_function((row, col), name);

            for ((start_side, end_side), weight) in room_edges.iter() {
                assert_ne!(*start_side, Side::Right);
                let (start_row, start_col, start_side) = if *start_side == Side::Bottom {
                    if row == grid.height() - 1 {
                        (row, col, Side::Bottom) //Use bottom when on the bottom row
                    } else {
                        (row + 1, col, Side::Top) //otherwise use the top of the row below
                    }
                } else {
                    (row, col, *start_side)
                };
                let (end_row, end_col, end_side) = if *end_side == Side::Bottom {
                    if row == grid.height() - 1 {
                        (row, col, Side::Bottom) //Use bottom when on the bottom row
                    } else {
                        (row + 1, col, Side::Top) //Otherwise use the top of the row below
                    }
                } else if *end_side == Side::Right {
                    if col == grid.width() - 1 {
                        (row, col, Side::Right) //Use right when on the right-most column
                    } else {
                        (row, col + 1, Side::Left) //Otherwise use left of the next column
                    }
                } else {
                    (row, col, *end_side)
                };
                graph
                    .add_edge_with_weight(
                        RowColAndSide(start_row, start_col, start_side),
                        RowColAndSide(end_row, end_col, end_side),
                        *weight,
                    )
                    .unwrap();
            }
        }
    }

    //Now calculate the lengths - we are making the assumption that doors are always in the centre of the side (which gives the right answer)
    let top = RowColAndSide(0, grid.width() / 2, Side::Top);
    let left = RowColAndSide(grid.height() / 2, 0, Side::Left);
    let right = RowColAndSide(grid.height() / 2, grid.width() - 1, Side::Right);
    let bottom = RowColAndSide(grid.height() - 1, grid.width() / 2, Side::Bottom);

    let mut result = Edges::new();
    for (start, start_side) in &[(top, Side::Top), (left, Side::Left), (bottom, Side::Bottom)] {
        let distances: HashMap<RowColAndSide, usize> =
            graph.dijkstra(HashMap::new(), *start, |distances, visit, _name| {
                distances.insert(visit.id, visit.distance);
                true
            });
        for (end, end_side) in &[
            (top, Side::Top),
            (left, Side::Left),
            (right, Side::Right),
            (bottom, Side::Bottom),
        ] {
            if let Some(distance) = distances.get(end)
                && *distance > 0
            {
                result.insert((*start_side, *end_side), *distance);
            }
        }
    }

    Rc::new(result)
}

fn get_cell_edges(grid: &GridType, (row, col): (usize, usize)) -> Edges {
    let mut edges = Edges::new();

    let row = row as isize;
    let col = col as isize;

    let top = grid
        .get_i((row - 1).max(0), col)
        .ok()
        .filter(|c| *c == PATH)
        .zip(Some(Side::Top));
    let left = grid
        .get_i(row, (col - 1).max(0))
        .ok()
        .filter(|c| *c == PATH)
        .zip(Some(Side::Left));
    let right = grid
        .get_i(row, (col + 1).min(grid.width() as isize - 1))
        .ok()
        .filter(|c| *c == PATH)
        .zip(Some(Side::Right));
    let bottom = grid
        .get_i((row + 1).min(grid.height() as isize - 1), col)
        .ok()
        .filter(|c| *c == PATH)
        .zip(Some(Side::Bottom));

    let mut set_up_edges = |from: &Option<(char, Side)>,
                            to_1: &Option<(char, Side)>,
                            to_2: &Option<(char, Side)>,
                            to_3: &Option<(char, Side)>| {
        if let Some((_, from)) = from {
            for to in [to_1, to_2, to_3].into_iter().flatten().map(|tup| tup.1) {
                edges.insert((*from, to), 1);
            }
        }
    };

    set_up_edges(&top, &left, &right, &bottom);
    set_up_edges(&left, &top, &right, &bottom);
    set_up_edges(&bottom, &top, &left, &right);

    edges
}

fn calculate_mundane_paths(room: &RoomType) -> Rc<Edges> {
    calculate_paths_using_dijkstra(
        &room.mundane,
        |c| c == PATH,
        |coord, _| Rc::new(get_cell_edges(&room.mundane, coord)),
    )
}

fn calculate_recursive_paths(
    rooms: &Rooms,
    room: &RoomType,
    level: usize,
    cache: &mut Cache,
) -> Rc<Edges> {
    calculate_paths_using_dijkstra(
        &room.recursive,
        |_c| true,
        |_, name| calculate_paths(rooms, name, level - 1, cache),
    )
}

fn calculate_paths(rooms: &Rooms, room_name: char, level: usize, cache: &mut Cache) -> Rc<Edges> {
    //Memoized?
    if let Some(edges) = cache.get(&(room_name, level)) {
        return Rc::clone(edges);
    }

    let room = rooms.get(&room_name).unwrap();
    let edges = if level == 0 {
        calculate_mundane_paths(room)
    } else {
        calculate_recursive_paths(rooms, room, level, cache)
    };
    cache.insert((room_name, level), Rc::clone(&edges));
    edges
}

const NUMBER_OF_EXPANSIONS: usize = 8;

fn part1(rooms: &Rooms) -> usize {
    let mut cache = Cache::new();

    let edges = calculate_paths(rooms, 'T', NUMBER_OF_EXPANSIONS + 1, &mut cache);

    *edges.get(&(Side::Left, Side::Right)).unwrap() - 1 //start just inside the grid
}

fn part2(_rooms: &Rooms) -> usize {
    0
}

fn main() {
    let rooms: Rooms = utils::parse_lines(
        // "test-input.txt",
        "input.txt",
        Vec::new(),
        parse_line,
        utils::first,
    )
    .unwrap()
    .into_iter()
    .map(|r| Room {
        name: r.name,
        recursive: r.recursive.unwrap().build().unwrap(),
        mundane: r.mundane.unwrap().build().unwrap(),
    })
    .map(|r| (r.name, r))
    .collect();

    println!("Part 1: {}", part1(&rooms));
    println!("Part 2: {}", part2(&rooms));
}
