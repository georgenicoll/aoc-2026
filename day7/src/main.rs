use std::{
    collections::{HashMap, HashSet, VecDeque},
};

use anyhow::Result;
use itertools::Itertools;
use nalgebra::DMatrix;
use parse_display::{Display, FromStr};

type ID = String;

#[derive(Display, FromStr, Debug, Clone)]
#[display("{id} is between {other_1} and {other_2}")]
#[from_str(regex = r"^(?P<id>\w+) is between (?P<other_1>\w+) and (?P<other_2>\w+)$")]
struct IsBetween {
    id: ID,
    other_1: ID,
    other_2: ID,
}

#[derive(Display, FromStr, Debug, Clone)]
enum Instruction {
    #[display("{id} is at {x},{y}")]
    #[from_str(regex = r"^(?P<id>[\w]+) is at (?P<x>[+-]?\d+),(?P<y>[+-]?\d+)$")]
    IsAt { id: ID, x: isize, y: isize },
    #[display("{id} is {x},{y} from {other}")]
    #[from_str(regex = r"^(?P<id>\w+) is (?P<x>[+-]?\d+),(?P<y>[+-]?\d+) from (?P<other>\w+)$")]
    IsFrom {
        id: ID,
        x: isize,
        y: isize,
        other: ID,
    },
    #[display("{0}")]
    Between(IsBetween),
}

fn parse_line(_context: &mut (), line: String) -> Result<Instruction> {
    Ok(line.parse()?)
}

fn get_id(instruction: &Instruction) -> ID {
    match instruction {
        Instruction::IsAt { id, .. } => id.clone(),
        Instruction::IsFrom { id, .. } => id.clone(),
        Instruction::Between(IsBetween { id, .. }) => id.clone(),
    }
}

fn connected_instructions(instructions: &[Instruction], looking_for: &String) -> Vec<Instruction> {
    let mut edges: HashMap<ID, Vec<ID>> = HashMap::new();

    fn add_edges(edges: &mut HashMap<ID, Vec<ID>>, a: &ID, b: &ID) {
        edges.entry(a.to_string()).or_default().push(b.clone());
        edges.entry(b.to_string()).or_default().push(a.clone());
    }

    for instruction in instructions {
        match instruction {
            Instruction::IsAt { .. } => {},
            Instruction::IsFrom { id, other, .. } => {
                add_edges(&mut edges, id, other);
            },
            Instruction::Between(IsBetween { id, other_1, other_2 }) => {
                add_edges(&mut edges, id, other_1);
                add_edges(&mut edges, id, other_2);
                add_edges(&mut edges, other_1, other_2);
            },
        }
    }

    let mut components: HashSet<ID> = HashSet::new();
    let mut queue: VecDeque<&ID> = VecDeque::from([looking_for]);
    while let Some(next) = queue.pop_front() {
        if !components.insert(next.clone()) {
            continue;
        }
        if let Some(neighbours) = edges.get(next) {
            for neighbour in neighbours {
                queue.push_back(neighbour);
           }
        }
    }

    instructions.iter().filter(|instruction| components.contains(&get_id(instruction))).cloned().collect_vec()
}

const EPSILON: f64 = 1e-9;

fn solve(instructions: &[Instruction], looking_for: &ID) -> (isize, isize) {
    let ids: Vec<ID> = instructions.iter().flat_map(|i| match i {
        Instruction::IsAt { id, .. } => vec![id],
        Instruction::IsFrom { id, other, .. } => vec![id, other],
        Instruction::Between(b) => vec![&b.id, &b.other_1, &b.other_2],
    }).cloned().unique().collect();
    let variable_indexes: HashMap<String, usize> = ids.iter().enumerate().map(|(index, id)| (id.clone(), index)).collect();

    let mut a = DMatrix::<f64>::zeros(instructions.len(), variable_indexes.len());
    let mut b = DMatrix::<f64>::zeros(instructions.len(), 2);

    for (row, instruction) in instructions.iter().enumerate() {
        match instruction {
            Instruction::IsAt { id, x, y } => {
                let id_col = variable_indexes.get(id).unwrap();
                a[(row, *id_col)] += 1.0;
                b[(row, 0)] += *x as f64;
                b[(row, 1)] += *y as f64;
            },
            Instruction::IsFrom { id, x, y, other } => {
                let id_col = variable_indexes.get(id).unwrap();
                let other_col = variable_indexes.get(other).unwrap();
                a[(row, *id_col)] += 1.0;
                a[(row, *other_col)] -= 1.0;
                b[(row, 0)] += *x as f64;
                b[(row, 1)] += *y as f64;
            },
            Instruction::Between(IsBetween { id, other_1, other_2 }) => {
                let id_col = variable_indexes.get(id).unwrap();
                let other_1_col = variable_indexes.get(other_1).unwrap();
                let other_2_col = variable_indexes.get(other_2).unwrap();
                a[(row, *id_col)] += 2.0;
                a[(row, *other_1_col)] -= 1.0;
                a[(row, *other_2_col)] -= 1.0;
            },
        }
    }

    let svd = a.clone().svd(true, true);

    let rank = svd.singular_values.iter().filter(|&&s| s > EPSILON).count();
    let deficiency = ids.len() - rank;
    //We don't actually care about the deficiency as long as we get a solution for the one we're looking for - outputting it anyway
    println!("looking_for = {}, num_instructions = {}, rank = {}, deficiency = {}", looking_for, instructions.len(), rank, deficiency);

    let solution = svd.solve(&b, EPSILON).unwrap();

    let index = variable_indexes.get(looking_for).unwrap();
    (
        solution[(*index, 0)] as isize,
        solution[(*index, 1)] as isize,
    )
}

fn main() {
    let instructions = utils::parse_lines(
        //"test-input.txt",
        //"test-input-2.txt",
        "input.txt",
        (),
        parse_line,
        utils::second,
    )
    .unwrap();

    let components_1 = connected_instructions(&instructions, &"SHOVEL".to_string());
    let result_1 = solve(&components_1, &"SHOVEL".to_string());
    println!("Part 1: {:?}", result_1);

    let components_2 = connected_instructions(&instructions, &"X".to_string());
    let result_2 = solve(&components_2, &"X".to_string());
    println!("Part 2: {:?}", result_2);
}
