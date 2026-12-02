use anyhow::Result;
use itertools::Itertools;

#[derive(Debug, Default)]
struct Context {
    program: Vec<char>,
}

fn parse_line(context: &mut Context, line: String) -> Result<()> {
    context.program.extend(line.chars());
    Ok(())
}

fn waypoint(pos: usize) -> char {
    let pos_mod_6 = pos.rem_euclid(6);
    match pos_mod_6 {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => panic!("Unexpected mod")
    }
}

fn part1(program: &[char]) -> usize {
    let mut current: usize = 0;
    for next in program {
        current += 1;
        while waypoint(current) != *next {
            current += 1;
        }
    }
    current
}

fn ordering(waypoint: &char) -> usize {
    match waypoint {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => panic!("Unexpected waypoint"),
    }
}

fn part2(program: &[char]) -> usize {
    //We start at r so the max program ordering will always be rvbgyo consuming all of each multi-step...
    //We need a map of the 'waypoints required' to 'number of times we need to visit each waypoint'
    //with this ordering...
    let ordered_steps_needed = program
        .iter()
        .counts()
        .into_iter()
        .sorted_by(|a, b| {
            let a_ord = ordering(a.0);
            let b_ord = ordering(b.0);
            a_ord.cmp(&b_ord)
        });
    // println!("{:?}", ordered_steps_needed);

    //Be more efficient to just do a calculation on the steps and number of steps...
    //this is fine for the amount of input data
    let mut current: usize = 0;
    for (wp, num) in ordered_steps_needed {
        for _ in 0..num {
            current += 1;
            while waypoint(current) != *wp {
                current += 1;
            }
        }
    }
    current
}

fn main() {
    let context = utils::parse_lines(
        //"test-input.txt",
        "input.txt",
        Context::default(),
        parse_line,
        utils::first,
    ).unwrap();

    println!("Part 1: {}", part1(&context.program));
    println!("Part 2: {}", part2(&context.program));
}
