use anyhow::Result;
use itertools::Itertools;
use std::collections::BTreeMap;

fn parse_line(_context: &mut (), line: String) -> Result<usize> {
    Ok(line.parse::<usize>()?)
}

fn calculate(parsed: Vec<usize>) -> usize {
    parsed.iter().ch
    0
}

fn part1(parsed: Vec<usize>) -> usize {
    //count the number of each id
    let mut idcounts: BTreeMap<usize, usize> = BTreeMap::new();
    for n in parsed {
        idcounts.entry(n).and_modify(|c| *c += 1).or_insert(1);
    }
    // println!("Counts: {:?}", idcounts);
    //convert to a map of count to ids with that count
    let mut countids: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (id, count) in idcounts {
        countids.entry(count).or_insert(Vec::new()).push(id);
    }
    // println!("Count IDs: {:?}", countids);
    //ids for the highest ones
    let mut product = 1;
    let mut num_processed = 0;
    for (_, ids) in countids.iter().rev() {
        for id in ids {
            product *= id;
            num_processed += 1;
            if num_processed >= 3 {
                return product;
            }
        }
    }
    product
}

fn part2(parsed: Vec<usize>) -> usize {
    //count the number of each id
    let mut idcounts: BTreeMap<usize, usize> = BTreeMap::new();
    for n in parsed {
        idcounts.entry(n).and_modify(|c| *c += 1).or_insert(1);
    }
    // println!("Counts: {:?}", idcounts);
    //convert to a map of count to ids with that count
    let mut countids: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (id, count) in idcounts {
        countids.entry(count).or_insert(Vec::new()).push(id);
    }
    // println!("Count IDs: {:?}", countids);
    //ids for the highest ones
    let mut product = 1;
    let mut num_processed = 0;
    for (_, ids) in countids.iter() {
        for id in ids {
            product *= id;
            num_processed += 1;
            if num_processed >= 3 {
                return product;
            }
        }
    }
    product
}


fn main() {
    let parsed = utils::parse_lines(
        // "test-input.txt",
        "input.txt",
        (),
        parse_line,
        utils::second,
    ).unwrap();

    // println!("{}", parsed.iter().format("\n"));
    calculate(parsed.clone());
    println!("Part 1: {}", part1(parsed.clone()));
    println!("Part 2: {}", part2(parsed.clone()));
}
