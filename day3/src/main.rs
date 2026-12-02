use anyhow::Result;
use itertools::Itertools;

fn parse_line(_context: &mut (), line: String) -> Result<i32> {
    Ok(line.parse::<i32>()?)
}

fn part1(parsed: &[i32]) -> usize {
    parsed.len()
}

fn part2(parsed: &[i32]) -> i32 {
    parsed.iter().sum()
}


fn main() {
    let parsed = utils::parse_lines(
        "test-input.txt",
        (),
        parse_line,
        utils::second,
    ).unwrap();

    println!("{}", parsed.iter().format("\n"));
    println!("Part 1: {}", part1(&parsed));
    println!("Part 2: {}", part2(&parsed));
}
