use core::num;
use std::{collections::{HashMap, HashSet}, mem::swap, os::unix::process};

use anyhow::Result;
use itertools::Itertools;
use parse_display::{Display, FromStr};

type ID = String;
type Coord = (isize, isize);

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
    #[display("{id} is between {other_1} and {other_2}")]
    #[from_str(regex = r"^(?P<id>\w+) is between (?P<other_1>\w+) and (?P<other_2>\w+)$")]
    IsBetween { id: ID, other_1: ID, other_2: ID },
}

fn parse_line(_context: &mut (), line: String) -> Result<Instruction> {
    Ok(line.parse()?)
}

fn pre_process(instructions: &[Instruction], looking_for: &ID) -> Vec<Instruction> {
    let mut processed: Vec<Instruction> = Vec::new();
    let mut between_instructions: HashMap<ID, Vec<Instruction>> = HashMap::new();

    for instruction in instructions {
        match instruction {
            Instruction::IsBetween {
                id,
                other_1,
                 other_2,
            } => {
                between_instructions.entry(id).or_default().push(instruction.clone());
            },
            _ => processed.push(instruction.clone()),
        }
    }

    let mut mapped_to: HashMap<String, String> = HashMap::new();
    //Now collapse all of the instructions down - note we should always keep looking_for when it's in there
    for (id, instructions) in between_instructions {
        let others: HashSet<String> = instructions.iter().fold(HashSet::default(), |acc, id| {
            acc.insert(id.clone());
            acc
        });
    }

    processed
}

fn calculate(instructions: &[Instruction], looking_for: ID) -> Coord {
    let mut memory: HashMap<ID, Coord> = HashMap::new();
    let mut instructions = instructions.iter().cloned().collect_vec();
    let mut next_instructions: Vec<Instruction> = Vec::new();

    loop {
        let num_left = instructions.len();
        for instruction in &instructions {
            let mut processed = false;
            match instruction {
                Instruction::IsAt { id, x, y } => {
                    if !memory.contains_key(id) {
                        memory.insert(id.clone(), (*x, *y));
                        processed = true;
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
                        processed = true;
                    }
                    if other_pos.is_none()
                        && let Some((id_x, id_y)) = id_pos
                    {
                        memory.insert(other.clone(), (id_x - x, id_y - y));
                        processed = true;
                    }
                }
                Instruction::IsBetween {
                    id,
                    other_1,
                    other_2,
                } => {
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
                            processed = true;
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
                            processed = true;
                        }
                        if other_1_pos.is_none()
                            && let Some((other_2_x, other_2_y)) = other_2_pos
                        {
                            memory.insert(
                                other_1.clone(),
                                (id_x + (id_x - other_2_x), id_y + (id_y - other_2_y)),
                            );
                            processed = true;
                        }
                    }
                }
            }

            if !processed {
                next_instructions.push(instruction.clone());
            }
        }

        if num_left == next_instructions.len() {
            println!("Remaining {}", num_left);
            println!("================================================================================");
            println!("{}", next_instructions.iter().join("\n"));
            println!("================================================================================");
            println!("\n{:?}", memory);
            println!("================================================================================");
            panic!("None were processed");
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

    // println!(
    //     "{}\n\nThere are {} instructions\n",
    //     instructions.iter().format("\n"),
    //     instructions.len()
    // );
    // println!(
    //     "Part 1: {:?}",
    //     calculate(&instructions, "SHOVEL".to_string())
    // );
    println!("Part 2: {:?}", calculate(&instructions, "TBMM".to_string()));
}
