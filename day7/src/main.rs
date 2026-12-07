use std::{
    collections::{HashMap, HashSet, VecDeque},
    mem::swap,
};

use anyhow::Result;
use itertools::Itertools;
use nalgebra::DMatrix;
use parse_display::{Display, FromStr};

type ID = String;
type Coord = (isize, isize);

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

fn get_mappings(instructions: &[Instruction]) -> HashMap<String, HashSet<String>> {
    let mut between_instructions: HashMap<ID, Vec<IsBetween>> = HashMap::new();

    for instruction in instructions {
        match instruction {
            Instruction::Between(is_between) => {
                between_instructions
                    .entry(is_between.id.clone())
                    .or_default()
                    .push(is_between.clone());
            }
            _ => (),
        }
    }

    let mut mapped_to: HashMap<String, HashSet<String>> = HashMap::new();
    //Now collapse all of the instructions down - note we should always keep looking_for when it's in there
    for (_, instructions) in between_instructions {
        if instructions.len() < 2 {
            continue;
        }
        //Find any intersections
        for i in 0..(instructions.len() - 1) {
            for j in (i + 1)..(instructions.len()) {
                let instruction_1 = &instructions[i];
                let instruction_2 = &instructions[j];
                let others_1: HashSet<String> =
                    vec![instruction_1.other_1.clone(), instruction_1.other_2.clone()]
                        .into_iter()
                        .collect();
                let others_2: HashSet<String> =
                    vec![instruction_2.other_1.clone(), instruction_2.other_2.clone()]
                        .into_iter()
                        .collect();
                let intersection = others_1.intersection(&others_2).collect_vec();
                if intersection.len() == 1 {
                    let difference = others_1.symmetric_difference(&others_2).collect_vec();
                    assert_eq!(difference.len(), 2);
                    //map
                    mapped_to
                        .entry(difference[0].clone())
                        .or_default()
                        .insert(difference[1].clone());
                    mapped_to
                        .entry(difference[1].clone())
                        .or_default()
                        .insert(difference[0].clone());
                }
            }
        }
    }

    mapped_to
}

fn process_remaining(instructions: &[Instruction], memory: &mut HashMap<ID, Coord>) -> bool {
    let mut instructions_by_id: HashMap<ID, IsBetween> = HashMap::new();
    //We put the instructions in a map - let's see if we can work out where everything is by
    //treating the IsBetweens as a graph
    for instruction in instructions {
        match instruction {
            Instruction::Between(is_between) => {
                instructions_by_id.insert(is_between.id.clone(), is_between.clone());
            },
            _ => (),
        }
    }

    false
}

fn calculate(instructions: &[Instruction], looking_for: ID) -> Coord {
    let mut memory: HashMap<ID, Coord> = HashMap::new();
    let mappings = get_mappings(instructions);
    let mut instructions = instructions.iter().cloned().collect_vec();
    let mut next_instructions: Vec<Instruction> = Vec::new();

    println!("{:?}", mappings);

    loop {
        let num_left = instructions.len();
        for instruction in &instructions {
            let mut processed_id: Option<String> = None;

            match instruction {
                Instruction::IsAt { id, x, y } => {
                    if !memory.contains_key(id) {
                        memory.insert(id.clone(), (*x, *y));
                        processed_id = Some(id.clone());
                    }
                }
                Instruction::IsFrom { id, x, y, other } => {
                    //We can calculate this both ways
                    let id_pos = memory.get(id).copied();
                    let other_pos = memory.get(other).copied();
                    if id_pos.is_none()
                        && let Some((other_x, other_y)) = other_pos
                    {
                        memory.insert(id.clone(), (other_x + x, other_y + y));
                        processed_id = Some(id.clone());
                    }
                    if other_pos.is_none()
                        && let Some((id_x, id_y)) = id_pos
                    {
                        memory.insert(other.clone(), (id_x - x, id_y - y));
                        processed_id = Some(other.clone());
                    }
                }
                Instruction::Between(IsBetween {
                    id,
                    other_1,
                    other_2,
                }) => {
                    //We can use this to calculate when we have 2 of the 3 required...
                    let id_pos = memory.get(id).copied();
                    let other_1_pos = memory.get(other_1).copied();
                    let other_2_pos = memory.get(other_2).copied();

                    if other_1_pos.is_some() && other_2_pos.is_some() && id_pos.is_none() {
                        if let Some((other_1_x, other_1_y)) = other_1_pos
                            && let Some((other_2_x, other_2_y)) = other_2_pos
                        {
                            memory.insert(
                                id.clone(),
                                (
                                    other_1_x + (other_2_x - other_1_x) / 2,
                                    other_1_y + (other_2_y - other_1_y) / 2,
                                ),
                            );
                            processed_id = Some(id.clone());
                        }
                    }
                    if let Some((id_x, id_y)) = id_pos {
                        if other_2_pos.is_none()
                            && let Some((other_1_x, other_1_y)) = other_1_pos
                        {
                            memory.insert(
                                other_2.clone(),
                                (id_x + (id_x - other_1_x), id_y + (id_y - other_1_y)),
                            );
                            processed_id = Some(other_2.clone());
                        }
                        if other_1_pos.is_none()
                            && let Some((other_2_x, other_2_y)) = other_2_pos
                        {
                            memory.insert(
                                other_1.clone(),
                                (id_x + (id_x - other_2_x), id_y + (id_y - other_2_y)),
                            );
                            processed_id = Some(other_1.clone());
                        }
                    }
                }
            }

            if let Some(id) = processed_id {
                //Update anything we map to from this one
                let mut processed: HashSet<String> = HashSet::new();
                let mut to_process: VecDeque<String> = VecDeque::new();
                to_process.push_back(id.clone());
                while let Some(next_id) = to_process.pop_front() {
                    processed.insert(next_id.clone());
                    if let Some(others) = mappings.get(&next_id) {
                        let coord = memory.get(&next_id).unwrap().clone();
                        for other in others {
                            if !processed.contains(other) {
                                memory.insert(other.clone(), coord.clone());
                                to_process.push_back(other.clone());
                            }
                        }
                    }
                }
            } else {
                next_instructions.push(instruction.clone());
            }
        }

        if num_left == next_instructions.len() {
            println!("Remaining {}", num_left);
            println!(
                "================================================================================"
            );
            println!("{}", next_instructions.iter().join("\n"));
            println!(
                "================================================================================"
            );
            println!("\n{:?}", memory);
            println!(
                "================================================================================"
            );
            panic!("Stuck");

            // let results = solve(&next_instructions, &[looking_for.clone()]);
            // for result in results {
            //     println!("{:?}", result);
            // }
            // return (0,0)
        } else {
            println!("Remaining to process: {}", next_instructions.len())
        }
        instructions.clear();

        if memory.contains_key(&looking_for) {
            break;
        }

        swap(&mut next_instructions, &mut instructions);
    }

    *memory.get(&looking_for).unwrap()
}

fn get_id(instruction: &Instruction) -> ID {
    match instruction {
        Instruction::IsAt { id, .. } => id.clone(),
        Instruction::IsFrom { id, .. } => id.clone(),
        Instruction::Between(IsBetween { id, .. }) => id.clone(),
    }
}

fn connected_instructions(instructions: &[Instruction], looking_for: &String) -> Vec<Instruction> {
    let mut adj: HashMap<ID, Vec<ID>> = HashMap::new();

    fn add_adjacent(adj: &mut HashMap<ID, Vec<ID>>, a: &ID, b: &ID) {
        adj.entry(a.to_string()).or_default().push(b.clone());
        adj.entry(b.to_string()).or_default().push(a.clone());

    }

    for instruction in instructions {
        match instruction {
            Instruction::IsAt { .. } => {},
            Instruction::IsFrom { id, other, .. } => {
                add_adjacent(&mut adj, id, other);
            },
            Instruction::Between(IsBetween { id, other_1, other_2 }) => {
                add_adjacent(&mut adj, id, other_1);
                add_adjacent(&mut adj, id, other_2);
                add_adjacent(&mut adj, other_1, other_2);
            },
        }
    }

    let mut components: HashSet<ID> = HashSet::new();
    let mut queue: VecDeque<&ID> = VecDeque::from([looking_for]);
    while let Some(next) = queue.pop_front() {
        if !components.insert(next.clone()) {
            continue;
        }
        if let Some(neighbours) = adj.get(next) {
            for neighbour in neighbours {
                queue.push_back(neighbour);
           }
        }
    }

    instructions.iter().filter(|instruction| components.contains(&get_id(*instruction))).cloned().collect_vec()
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
    println!("rank = {}, deficiency = {}", rank, deficiency);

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
