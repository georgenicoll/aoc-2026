use anyhow::Result;
use itertools::Itertools;

fn parse_line(_context: &mut (), line: String) -> Result<String> {
    Ok(line.clone())
}

fn min_instructions(barcode: &[char]) -> usize {
    'outer: for length in 1..(barcode.len() + 1) {
        let mut candidate = barcode[0..length].iter().collect_vec();
        //Check through each chunk.   As we progress, we can fill in what the ? would need to be in the candidate
        for chunk in barcode.chunks(length) {
            for i in 0..chunk.len() {
                if chunk[i] == '?' {
                    //don't need to check - the question mark can be anything in the program,
                    continue;
                }
                if *candidate[i] == '?' {
                    //now we can set what needs to be in the candidate at this position
                    candidate[i] = &chunk[i];
                    continue;
                }
                //no ? in either. If they don't match, we can reject this candidate
                if chunk[i] != *candidate[i] {
                    continue 'outer;
                }
            }
        }
        // this length has satisfied it
        return length;
    }
    //has to be the full length
    barcode.len()
}

fn part1(parsed: &[String]) -> usize {
    parsed.iter().map(|code| min_instructions(&code.chars().collect_vec())).sum()
}

fn part2(parsed: &str) -> usize {
    min_instructions(&parsed.chars().collect_vec())
}


fn main() {
    let parsed = utils::parse_lines(
        // "test-input.txt",
        // "test-input-2.txt",
        "input.txt",
        (),
        parse_line,
        utils::second,
    ).unwrap();

    println!("Part 1: {}", part1(&parsed));
    println!("Part 2: {}", part2(&parsed.concat()));
}
