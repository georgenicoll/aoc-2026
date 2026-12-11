use anyhow::Result;
use itertools::Itertools;
use parse_display::{Display, FromStr};

type ValueType = isize;

#[derive(Display, FromStr, Debug, Clone, Copy)]
enum Comparison {
    #[display(">")]
    GreaterThan,
    #[display("<")]
    LessThan,
}

#[derive(Display, FromStr, Debug, Clone, Copy)]
#[display("acc {comparison} {value}")]
struct Condition {
    comparison: Comparison,
    value: ValueType,
}

impl Condition {
    fn first_valid_value(&self) -> ValueType {
        match self.comparison {
            Comparison::GreaterThan => self.value + 1,
            Comparison::LessThan => self.value - 1,
        }
    }
}

#[derive(Display, FromStr, Debug, Clone, Copy)]
enum Instruction {
    #[display("acc = acc + {value}{condition}")]
    Add {
        value: ValueType,
        #[display(" if {}", opt)]
        condition: Option<Condition>,
    },
    #[display("acc = {value} - acc{condition}")]
    Subtract {
        value: ValueType,
        #[display(" if {}", opt)]
        condition: Option<Condition>,
    },
}

fn parse_line(_context: &mut (), line: String) -> Result<Instruction> {
    Ok(line.parse::<Instruction>()?)
}

fn evaluate_condition(acc: ValueType, condition: &Condition) -> bool {
    match condition {
        Condition{ comparison: Comparison::LessThan, value } => {
            acc < *value
        },
        Condition{ comparison: Comparison::GreaterThan, value} => {
            acc > *value
        },
    }
}

fn evaluate_condition_opt(acc: ValueType, condition: &Option<Condition>) -> bool {
    match condition {
        Some(condition) => evaluate_condition(acc, condition),
        _ => true,
    }
}

fn run_instruction(acc: ValueType, instruction: &Instruction) -> ValueType {
    match instruction {
        Instruction::Add { value, condition } => {
            if evaluate_condition_opt(acc, condition) {
                acc + value
            } else {
                acc
            }
        },
        Instruction::Subtract { value, condition } => {
            if evaluate_condition_opt(acc, condition) {
                value - acc
            } else {
                acc
            }
        },
    }
}

fn run_instructions(acc: ValueType, instructions: &[Instruction]) -> ValueType {
    let mut acc = acc;
    for instruction in instructions {
        // let old_acc = acc;
        acc = run_instruction(acc, instruction);
        // println!("{}: {} -> {}", instruction, old_acc, acc)
    }
    acc
}

fn part1(instructions: &[Instruction], initial_value: ValueType) -> ValueType {
    run_instructions(initial_value, instructions)
}

type ValueRange = (ValueType, ValueType);

fn collapse_ranges(mut accs: Vec<ValueRange>) -> Vec<ValueRange> {
    accs.sort_by(|(start_1, end_1), (start_2, end_2)| {
        start_1.cmp(start_2).then(end_1.cmp(end_2))
    });
    let mut collapsed = Vec::new();
    let mut iter = accs.into_iter();
    let mut current = iter.next().unwrap();
    for range in iter {
        //If these join up then combine them
        if current.1 >= range.0 - 1  {
            current = (current.0, range.1.max(current.1))
        } else {
            collapsed.push(current);
            current = range;
        }
    }
    collapsed.push(current);
    collapsed
}

fn rev_instruction(accs: Vec<ValueRange>, instruction: &Instruction) -> Vec<ValueRange> {

    fn apply_condition(
        original_range: &ValueRange,
        new_accs: &mut Vec<ValueRange>,
        condition: &Condition,
        new_acc_range: ValueRange,
    ) {
        //add anything in the original that wouldn't match - these could float stright through
        let original_start_match = evaluate_condition(original_range.0, condition);
        let original_end_match = evaluate_condition(original_range.1, condition);
        match (original_start_match, original_end_match) {
            (true, true) => {}, //all would match they would have been transformed so ignore all of the original
            (false, false) => { //None matched - keep all of the original
                new_accs.push(*original_range);
            },
            (true, false) => { //lower end matches, only keep the upper end
                new_accs.push((condition.value, original_range.1));
            },
            (false, true) => { //upper end matches, only keep the lower end
                new_accs.push((original_range.0, condition.value));
            },
        }
        //add anything in the new that would match - these would get applied down to the original
        let start_match = evaluate_condition(new_acc_range.0, condition);
        let end_match = evaluate_condition(new_acc_range.1, condition);
        match (start_match, end_match) {
            (true, true) => { //all match add all of the new
                new_accs.push(new_acc_range);
            },
            (false, false) => {}, //None match don't use any
            (true, false) => { //lower end matches add the values from the lower end
                new_accs.push((new_acc_range.0, condition.first_valid_value()));
            },
            (false, true) => { //upper end matches add the values from the upper end
                new_accs.push((condition.first_valid_value(), new_acc_range.1));
            },
        }
    }

    let mut new_accs = Vec::new();
    match instruction {
        Instruction::Add { value, condition: None } => {
            //No condition just reverse the add
            for range in accs.iter() {
                new_accs.push((range.0 - value, range.1 - value))
            }
        },
        Instruction::Add { value, condition: Some(condition) } => {
            for range in accs.iter() {
                apply_condition(range, &mut new_accs, condition, (range.0 - value, range.1 - value));
            }
        },
        Instruction::Subtract { value, condition: None } => {
            //No condition just reverse the subtract
            for range in accs.iter() {
                new_accs.push((value - range.1, value - range.0)); //1 is bigger so value-1 is smaller
            }
        },
        Instruction::Subtract { value, condition: Some(condition) } => {
            for range in accs.iter() {
                apply_condition(range, &mut new_accs, condition, (value - range.1, value - range.0));
            }
        },
    }
    collapse_ranges(new_accs)
}

fn part2(instructions: &[Instruction], item_id: ValueType) -> usize {
    //parse backwards from the id we want (in the acc) this should get us a tree of possible values
    let mut accs: Vec<ValueRange> = Vec::from([ (item_id, item_id) ]);
    for instruction in instructions.iter().rev() {
        accs = rev_instruction(accs, instruction);
    }
    println!("Finished: {}", accs.len());
    accs.iter().fold(0, |acc, range| {
        acc + (range.1 - range.0) as usize + 1
    })
}

fn main() {
    let instructions = utils::parse_lines(
        //"test-input.txt",
        "input.txt",
        (),
        parse_line,
        utils::second,
    ).unwrap();

    println!("===\n{}\n===", instructions.iter().format("\n"));
    println!("Part 1: {}", part1(&instructions, 2026));
    println!("Part 2: {}", part2(&instructions, 2026));
}
