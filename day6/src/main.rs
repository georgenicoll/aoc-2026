use std::collections::{HashMap, HashSet};

use anyhow::Result;
use itertools::Itertools;

type Connections = HashMap<usize, HashSet<usize>>;

fn parse_line(context: &mut Connections, line: String) -> Result<()> {
    let splitted = line.split(&['-', ',']).collect_vec();
    let originating_node = splitted[0].parse::<usize>()?;
    let others = splitted
        .iter()
        .dropping(1)
        .fold(Vec::new(), |mut acc, item| {
            acc.push(item.parse::<usize>().unwrap());
            acc
        });
    for other in others {
        context.entry(originating_node).or_default().insert(other);
        context.entry(other).or_default().insert(originating_node);
    }
    Ok(())
}

/// Choose the next node
/// Returns (node, is_end)
fn choose_next_top_row_node(
    connections: &Connections,
    from: usize,
    added: &HashSet<usize>,
) -> (usize, bool) {
    //find the connected node with the fewest not yet added connected nodes
    let mut from_connections = connections.get(&from).unwrap().clone();
    from_connections.retain(|node| !added.contains(node));

    let next_node = from_connections
        .iter()
        .sorted_by(|a, b| {
            let a_connections = connections.get(*a).unwrap();
            let b_connections = connections.get(*b).unwrap();
            a_connections.len().cmp(&b_connections.len())
        })
        .next()
        .unwrap();

    //End when the next_node has only 1 non-added connection
    let num_next_node_connections = connections
        .get(next_node)
        .unwrap()
        .iter()
        .filter(|&node| !added.contains(node))
        .count();

    (*next_node, num_next_node_connections == 1)
}

fn find_common_node(
    connections: &Connections,
    a: usize,
    b: usize,
    added: &HashSet<usize>,
) -> usize {
    let mut connections_a = connections.get(&a).unwrap().clone();
    connections_a.retain(|node| !added.contains(node));

    let mut connections_b = connections.get(&b).unwrap().clone();
    connections_b.retain(|node| !added.contains(node));

    *connections_a.intersection(&connections_b).next().unwrap()
}

type Row = Vec<usize>;
type Rows = Vec<Row>;
type Coordinates = HashMap<usize, (usize, usize)>;

fn insert_node(
    added: &mut HashSet<usize>,
    coordinates: &mut Coordinates,
    row_storage: &mut Row,
    row: usize,
    node_id: usize,
) {
    coordinates.insert(node_id, (row, row_storage.len()));
    row_storage.push(node_id);
    added.insert(node_id);
}

fn populate_top_row(
    connections: &Connections,
    added: &mut HashSet<usize>,
    coordinates: &mut Coordinates,
) -> Row {
    //Find a corner, we're going to put everything into a grid - this will be the top left
    let corner = connections.iter().find(|item| item.1.len() == 2).unwrap();

    let mut top_row = Row::new();
    insert_node(added, coordinates, &mut top_row, 0, *corner.0);

    let mut from = *corner.0;
    loop {
        let (node, is_end) = choose_next_top_row_node(connections, from, &added);
        insert_node(added, coordinates, &mut top_row, 0, node);
        if is_end {
            break;
        }
        from = node
    }

    top_row
}

fn populate_next_row(
    connections: &Connections,
    added: &mut HashSet<usize>,
    coordinates: &mut Coordinates,
    last_row: &Row,
    row_index: usize,
) -> Row {
    let mut next_row = Row::new();

    //Seed the first node on the new row
    let first_last = last_row[0];
    let mut first_connections = connections.get(&first_last).unwrap().clone();
    first_connections.retain(|node| !added.contains(node));

    let mut from = *first_connections.iter().next().unwrap();
    insert_node(
        added,
        coordinates,
        &mut next_row,
        row_index,
        from,
    );

    while next_row.len() < last_row.len() {
        let last_node = last_row[next_row.len()];
        let next_node = find_common_node(connections, from, last_node, &added);

        insert_node(
            added,
            coordinates,
            &mut next_row,
            row_index,
            next_node,
        );

        from = next_node
    }

    next_row
}

fn populate_rows(connections: &Connections) -> (Rows, Coordinates) {
    let mut added: HashSet<usize> = HashSet::new();
    let mut coordinates = Coordinates::new();

    let top_row = populate_top_row(connections, &mut added, &mut coordinates);

    //Now we have enough info to populate the following rows
    let mut rows = Rows::new();
    rows.push(top_row.clone());

    let mut last_row = top_row;
    while added.len() < connections.len() {
        let next_row = populate_next_row(connections, &mut added, &mut coordinates, &last_row, rows.len());
        rows.push(next_row.clone());
        last_row = next_row;
    }

    (rows, coordinates)
}

fn coordinate_difference(a: (usize, usize), b: (usize, usize)) -> (isize, isize) {
    (a.0 as isize - b.0 as isize, a.1 as isize - b.1 as isize)
}

type TransformationFunction = fn((usize, usize), (usize, usize)) -> (usize, usize);

enum Transformation {
    Leaf(TransformationFunction),
    Composed(&'static [Transformation]),
}

impl Transformation {
    fn apply(&self, dimensions: (usize, usize), coordinate: (usize, usize)) -> (usize, usize) {
        match self {
            Transformation::Leaf(f) => f(dimensions, coordinate),
            Transformation::Composed(transformations) => transformations
                .iter()
                .fold(coordinate, |coord, transformation| {
                    transformation.apply(dimensions, coord)
                }),
        }
    }
}

fn identity((_, _): (usize, usize), (row, col): (usize, usize)) -> (usize, usize) {
    (row, col)
}

fn flip_vertically((_, width): (usize, usize), (row, col): (usize, usize)) -> (usize, usize) {
    (row, width - 1 - col)
}

fn rotate_90((_, width): (usize, usize), (row, col): (usize, usize)) -> (usize, usize) {
    (col, width - 1 - row)
}

const TRANSFORMATIONS: &[(&str, Transformation)] = &[
    ("identity", Transformation::Leaf(identity)),
    ("rotate 90", Transformation::Leaf(rotate_90)),
    (
        "rotate 180",
        Transformation::Composed(&[
            Transformation::Leaf(rotate_90),
            Transformation::Leaf(rotate_90),
        ]),
    ),
    (
        "rotate 270",
        Transformation::Composed(&[
            Transformation::Leaf(rotate_90),
            Transformation::Leaf(rotate_90),
            Transformation::Leaf(rotate_90),
        ]),
    ),
    ("flip", Transformation::Leaf(flip_vertically)),
    (
        "flip + rotate 90",
        Transformation::Composed(&[
            Transformation::Leaf(flip_vertically),
            Transformation::Leaf(rotate_90),
        ]),
    ),
    (
        "flip + rotate 180",
        Transformation::Composed(&[
            Transformation::Leaf(flip_vertically),
            Transformation::Leaf(rotate_90),
            Transformation::Leaf(rotate_90),
        ]),
    ),
    (
        "flip + rotate 270",
        Transformation::Composed(&[
            Transformation::Leaf(flip_vertically),
            Transformation::Leaf(rotate_90),
            Transformation::Leaf(rotate_90),
            Transformation::Leaf(rotate_90),
        ]),
    ),
];

fn part1(connections: &Connections) -> usize {
    let (rows, _) = populate_rows(connections);

    let height = rows.len();
    let width = rows[0].len();
    println!("(height, width): ({}, {})", height, width);

    rows[rows.len() / 2][rows[0].len() / 2]
}

fn part2(
    connections: &Connections,
    id_coordinates: &[(usize, usize); 3],
    wanted_id: usize,
) -> (isize, isize) {
    let (rows, coordinates) = populate_rows(connections);

    let height = rows.len();
    let width = rows[0].len();

    //We need to work out which orientation puts the lights into the correct spacing
    let co_ord_difference_1_to_2 = coordinate_difference(id_coordinates[0], id_coordinates[1]);
    let co_ord_difference_2_to_3 = coordinate_difference(id_coordinates[1], id_coordinates[2]);
    let co_ord_difference_1_to_3 = coordinate_difference(id_coordinates[0], id_coordinates[2]);

    println!(
        "Wanted differences: 1 -> 2 {:?}, 2 -> 3 {:?}, 1 -> 3 {:?}",
        co_ord_difference_1_to_2, co_ord_difference_2_to_3, co_ord_difference_1_to_3
    );

    let co_ord_1 = *coordinates.get(&1).unwrap();
    let co_ord_2 = *coordinates.get(&2).unwrap();
    let co_ord_3 = *coordinates.get(&3).unwrap();

    let mut found = (0, 0);
    for (name, transformation) in TRANSFORMATIONS {
        println!("Trying {}...", name);
        let transformed_1 = transformation.apply((height, width), co_ord_1);
        let transformed_2 = transformation.apply((height, width), co_ord_2);
        let transformed_3 = transformation.apply((height, width), co_ord_3);

        let trans_diff_1_to_2 = coordinate_difference(transformed_1, transformed_2);
        let trans_diff_2_to_3 = coordinate_difference(transformed_2, transformed_3);
        let trans_diff_1_to_3 = coordinate_difference(transformed_1, transformed_3);

        if co_ord_difference_1_to_2 == trans_diff_1_to_2
            && co_ord_difference_1_to_3 == trans_diff_1_to_3
            && co_ord_difference_2_to_3 == trans_diff_2_to_3
        {
            println!("  Differences Match!");

            let diff1 = coordinate_difference(id_coordinates[0], transformed_1);
            let diff2 = coordinate_difference(id_coordinates[1], transformed_2);
            let diff3 = coordinate_difference(id_coordinates[2], transformed_3);

            if diff1 != diff2 || diff2 != diff3 {
                panic!(
                    "We are expecting all differences to the matching transformed to be identical"
                );
            }

            let wanted = coordinates.get(&wanted_id).unwrap();
            let transformed_wanted = transformation.apply((height, width), *wanted);
            found = (
                transformed_wanted.0 as isize + diff1.0,
                transformed_wanted.1 as isize + diff1.1,
            );

            break;
        }
    }

    found
}

fn main() {
    let (file_name, light_coordinates, wanted_id) =
        //("test-input.txt", &[(11,20),(10,22),(12,20)], 7);
        ("input.txt", &[(47, 30), (29, 59), (56, 35)], 2026);

    let connections =
        utils::parse_lines(file_name, Connections::new(), parse_line, utils::first).unwrap();

    println!("Part 1: {}", part1(&connections.clone()));
    println!(
        "Part 2: {:?}",
        part2(&connections.clone(), light_coordinates, wanted_id)
    );
}
