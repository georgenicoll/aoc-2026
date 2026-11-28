use aoc_2025::Rotation;
use anyhow::Result;
use itertools::Itertools;

fn parse_rotation(_context: &(), line: String) -> Result<Rotation> {
    Ok(line.parse::<Rotation>()?)
}

fn main() {
    let rotations = utils::parse_lines(
        // "../zz_aoc-2025/test-input.txt",
        "../zz_aoc-2025/input.txt",
        (),
        |ctx, line| parse_rotation(ctx, line),
        utils::second).unwrap();

    println!("{}", rotations.iter().format("\n"));

    println!("Part 1: {}", aoc_2025::day_1_part1(&rotations));
    println!("Part 2: {}", aoc_2025::day_1_part2(&rotations));
}
