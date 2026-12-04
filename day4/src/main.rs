use std::result;

use anyhow::Result;
use itertools::Itertools;

fn parse_line(_context: &mut (), line: String) -> Result<String> {
    Ok(line.clone())
}

const POSSIBLE_VALUES: &[char] = &['r','o','y','g','b','v'];

fn generate_instructions(position: usize, length: usize, barcode: &[char]) -> Vec<Vec<char>> {
    let mut candidates = Vec::new();
    let base_candidate = barcode[0..length].iter().copied().collect_vec();
    //check the value at position, if it's a '?' then we need to generate all combinations,
    //otherwise just take as is
    if base_candidate[position] != '?' {
        candidates.push(base_candidate);
    } else {
        //replace the ? with each of the possible values
        for c in POSSIBLE_VALUES {
            let mut candidate = base_candidate.clone();
            candidate[position] = *c;
            candidates.push(candidate);
        }
    }
    //If we are at the final level, then we have all candidates at the bottom level we're trying
    if position >= length - 1 {
        return candidates;
    }
    //otherwise we need to try all of the lower level candidates
    let mut final_candidates = Vec::new();
    for candidate in candidates {
        let mut next_candidates = generate_instructions(position + 1, length, &candidate);
        final_candidates.append(&mut next_candidates);
    }
    final_candidates
}

fn is_possible_program(program: &[char], barcode: &[char]) -> bool {
    for chunk in barcode.chunks(program.len()) {
        for n in 0..chunk.len() {
            if chunk[n] != '?' && chunk[n] != program[n] {
                return false
            }
        }
    }
    true
}

fn min_instructions(barcode: &[char]) -> usize {
    //May have to do the full code
    let mut length = barcode.len();
    //Try the shortest possible
    'outer: for l in 1..(barcode.len() + 1) {
        let candidates = generate_instructions(0, l, barcode);
        for candidate in candidates {
            if is_possible_program(&candidate, barcode) {
                length = l;
                break 'outer;
            }
        }
    }
    println!("{:?} -> {}", barcode, length);
    length
}

fn min_instructions_2(barcode: &[char]) -> usize {
    let mut result = barcode.len();

    'outer: for length in 1..(barcode.len() + 1) {
        let mut candidate = barcode[0..length].iter().collect_vec();
        //Check through each chunk.   As we progress, we can fill in what the ? would need to be in the candidate
        for chunk in barcode.chunks(length) {
            for i in 0..chunk.len() {
                if chunk[i] == '?' {
                    //don't need to check - the question mark can be anything in the program,
                    //we can't set anything in the program
                    continue;
                }
                if *candidate[i] == '?' {
                    //candidate could currently be anything - now it has to be what we see in the chunk
                    candidate[i] = &chunk[i];
                    continue;
                }
                //we don't have a '?' in either, check that they match and if not, this won't work so try the next one
                if chunk[i] != *candidate[i] {
                    continue 'outer;
                }
            }
        }
        // this length has satisfied it
        result = length;
        break;
    }

    println!("{:?} -> {}", barcode, result);
    result
}

fn part1(parsed: &Vec<String>) -> usize {
    parsed.iter().map(|code| min_instructions_2(&code.chars().collect_vec())).sum()
}

fn part2(parsed: &String) -> usize {
    min_instructions_2(&parsed.chars().collect_vec())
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

    // println!("{}", parsed.iter().format("\n"));
    println!("Part 1: {}", part1(&parsed));
    println!("Part 2: {}", part2(&parsed.concat()));
}
