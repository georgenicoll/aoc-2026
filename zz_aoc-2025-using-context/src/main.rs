use anyhow::Result;
use itertools::Itertools;
use aoc_2025::Rotation;

fn parse_rotation(context: &mut Vec<Rotation>, line: String) -> Result<()> {
    context.push(line.parse()?);
    Ok(())
}

fn main() {
    let rotations = utils::parse_lines(
        "../zz_aoc-2025/test-input.txt",
        Vec::new(),
        parse_rotation,
        utils::first
    ).unwrap();

    println!("{}", rotations.iter().format("\n"));

    println!("Part 1: {}", aoc_2025::day_1_part1(&rotations));
    println!("Part 2: {}", aoc_2025::day_1_part2(&rotations));
}
