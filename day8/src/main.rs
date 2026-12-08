use anyhow::Result;

type NumType = usize;

#[derive(Default, Debug)]
struct Context {
    seed: Option<String>,
    start: Option<NumType>,
    length: Option<NumType>,
}


fn parse_line(context: &mut Context, line: String) -> Result<()> {
    if context.seed.is_none() {
        context.seed = Some(line["Seed: ".len()..].to_string());
    } else if context.start.is_none() {
        context.start = Some(line["Password start: ".len()..].parse::<NumType>()?);
    } else {
        context.length = Some(line["Password length: ".len()..].parse::<NumType>()?);
    }
    Ok(())
}

fn char_in_seed(seed: &str, index: NumType) -> char {

    fn index_in_seed(seed: &str, index: NumType) -> (NumType, Option<char>) {
        if index < seed.len() as NumType {
            return (index, Some(seed.chars().nth(index as usize).unwrap()));
        }

        let a = 1.0;
        let b = 1.0;
        let c = ((index + 1 - seed.len() as NumType) as f64 * -2.0) as f64;

        let b_squared_minus_4ac = b * b - 4.0 * a * c;
        let root_b_squared_mins_4ac = b_squared_minus_4ac.sqrt();

        let numerator = -b + root_b_squared_mins_4ac;
        let denominator = 2.0 * a;

        //we are always slightly under (apart from the last one so go for ceil)
        let step_num = (numerator / denominator).ceil() as NumType;

        fn calculate_step_start(seed_length: NumType, step_num: NumType) -> NumType {
            let window_size = if step_num % 2 == 0 {
                (step_num + 1) * step_num / 2
            } else {
                //1 less window (so -1 cancels with the + 1 and add the steps for the last one)
                (step_num) * (step_num - 1) / 2 + step_num
            };
            window_size - step_num + seed_length
        }
        let step_start = calculate_step_start(seed.len(), step_num);

        //start index (remember this is reversed so we need)
        let start_index = step_num - 1;
        let next_index = start_index + (step_start + step_num - 1 - index);
        (next_index, None)
    }

    let mut current_index = index;
    loop {
        match index_in_seed(seed, current_index) {
            (_, Some(char)) => { return char },
            (next_index, _) => { current_index = next_index; }
        }
    }
}

fn get_password(seed: &str, start: NumType, length: NumType) -> String {
    (start - 1..start - 1 + length).map(|index| char_in_seed(&seed, index)).collect()
}

fn part1(context: &Context) -> String {
    get_password(
        &context.seed.clone().unwrap(),
        context.start.unwrap(),
        context.length.unwrap(),
    )
}

fn part2(context: &Context) -> String {
    get_password(
        &context.seed.clone().unwrap(),
        context.start.unwrap() + 100000000000000,
        context.length.unwrap(),
    )
}


fn main() {
    let context = utils::parse_lines(
        // "test-input.txt",
        //"my-test-input.txt",
        "input.txt",
        Context::default(),
        parse_line,
        utils::first,
    ).unwrap();

    println!("{:?}", context);
    println!("Part 1: {}", part1(&context));
    println!("Part 2: {}", part2(&context));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn individual_char_in_seed_is_corect() {
        let seed = "abcde".to_string();
        assert_eq!(char_in_seed(&seed, 19), 'e');
        assert_eq!(char_in_seed(&seed, 18), 'a');
        assert_eq!(char_in_seed(&seed, 17), 'c');
    }

    #[test]
    fn char_in_seed_is_corect() {
        let seed = "abcde".to_string();
        assert_eq!(char_in_seed(&seed, 0), 'a');
        assert_eq!(char_in_seed(&seed, 1), 'b');
        assert_eq!(char_in_seed(&seed, 2), 'c');
        assert_eq!(char_in_seed(&seed, 3), 'd');
        assert_eq!(char_in_seed(&seed, 4), 'e');
        assert_eq!(char_in_seed(&seed, 5), 'a');
        assert_eq!(char_in_seed(&seed, 6), 'c');
        assert_eq!(char_in_seed(&seed, 7), 'b');
        assert_eq!(char_in_seed(&seed, 8), 'e');
        assert_eq!(char_in_seed(&seed, 9), 'd');
        assert_eq!(char_in_seed(&seed, 10), 'c');
        assert_eq!(char_in_seed(&seed, 11), 'c');
        assert_eq!(char_in_seed(&seed, 12), 'a');
        assert_eq!(char_in_seed(&seed, 13), 'e');
        assert_eq!(char_in_seed(&seed, 14), 'd');
        assert_eq!(char_in_seed(&seed, 15), 'e');
        assert_eq!(char_in_seed(&seed, 16), 'b');
        assert_eq!(char_in_seed(&seed, 17), 'c');
        assert_eq!(char_in_seed(&seed, 18), 'a');
        assert_eq!(char_in_seed(&seed, 19), 'e');
        assert_eq!(char_in_seed(&seed, 20), 'c');
    }

}