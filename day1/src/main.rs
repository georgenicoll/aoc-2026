use anyhow::Result;
use itertools::Itertools;

fn parse_line(_context: &mut (), line: String) -> Result<usize> {
    Ok(line.parse::<usize>()?)
}

fn calculate(parsed: Vec<usize>, sorting_function: fn(&usize, &usize) -> std::cmp::Ordering) -> usize {
    //We assume that there are 3 highest with no ties - behaviour is undefined if that is not true
    parsed.iter()
        .counts() //count by iteam (Map<&usize, usize>)
        .iter()
        .sorted_by(|a, b| sorting_function(a.1, b.1))
        .take(3) //top 3 according to the sorting function
        .map(|it| *it.0) //just interested in the item
        .product::<usize>()
}

fn main() {
    let parsed = utils::parse_lines(
        // "test-input.txt",
        "input.txt",
        (),
        parse_line,
        utils::second,
    ).unwrap();

    println!("Part 1: {}", calculate(parsed.clone(), |a, b| a.cmp(b).reverse()));
    println!("Part 2: {}", calculate(parsed.clone(), |a, b| a.cmp(b)));
}
