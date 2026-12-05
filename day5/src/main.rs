use std::collections::HashSet;
use std::mem::swap;
use std::sync::LazyLock;

use anyhow::Result;
use derive_more::Display;
use itertools::Itertools;
use regex::Regex;

#[derive(Debug, Display, PartialEq)]
enum Key {
    #[display("[{_0}]")]
    Number(usize),
    #[display("[*{_0}]")]
    Mult(usize),
    #[display("[/{_0}]")]
    Div(usize),
    #[display("[{_0}->{_1}]")]
    Change(char, char),
    #[display("[oct]")]
    Oct,
    #[display("[bksp]")]
    Bksp,
}

type Builder = fn(&regex::Captures) -> Key;

static RULES: LazyLock<Vec<(Regex, Builder)>> = LazyLock::new(|| {
    vec![
        (Regex::new(r"^\[(\d+)\]$").unwrap(), |c| {
            Key::Number(c[1].parse().unwrap())
        }),
        (Regex::new(r"^\[\*(\d+)\]$").unwrap(), |c| {
            Key::Mult(c[1].parse().unwrap())
        }),
        (Regex::new(r"^\[/(\d+)\]$").unwrap(), |c| {
            Key::Div(c[1].parse().unwrap())
        }),
        (Regex::new(r"^\[(\d+)\->(\d+)\]$").unwrap(), |c| {
            Key::Change(c[1].chars().next().unwrap(), c[2].chars().next().unwrap())
        }),
        (Regex::new(r"^\[oct\]$").unwrap(), |_| Key::Oct),
        (Regex::new(r"^\[bksp\]$").unwrap(), |_| Key::Bksp),
    ]
});

fn parse(s: &str) -> Option<Key> {
    RULES
        .iter()
        .find_map(|(re, build)| re.captures(s).map(|c| build(&c)))
}

fn parse_line(_context: &mut (), line: String) -> Result<Vec<Key>> {
    Ok(line.split(" ").fold(Vec::new(), |mut acc, token| {
        acc.push(parse(token).unwrap());
        acc
    }))
}

fn press_on_zero(key: &Key) -> String {
    match *key {
        Key::Number(n) => format!("{}", n),
        Key::Change(x, y) => {
            if x == '0' {
                format!("{}", y)
            } else {
                "0".to_string()
            }
        },
        Key::Mult(_) => "0".to_string(),
        Key::Div(_) => "0".to_string(),
        Key::Oct => "0".to_string(),
        Key::Bksp => "0".to_string(),
    }
}

fn press_non_zero(current_display: &str, key: &Key) -> String {
    let current_num = current_display.parse::<usize>().unwrap();
    match *key {
        Key::Number(n) => format!("{}{}", current_display, n),
        Key::Mult(n) => format!("{}", current_num * n),
        Key::Div(n) => format!("{}", current_num / n),
        Key::Change(x, y) => current_display
            .chars()
            .map(|c| if c == x { y } else { c })
            .collect(),
        Key::Oct => format!("{:o}", current_num),
        Key::Bksp => {
            if current_display.len() <= 1 {
                "0".to_string()
            } else {
                let mut dropped = current_display.to_string();
                dropped.pop();
                dropped
            }
        }
    }
}

fn press_key(current_display: &str, key: &Key) -> String {
    if current_display == "0" {
        press_on_zero(key)
    } else {
        press_non_zero(current_display, key)
    }
}

fn hit_next_key(
    numbers: &mut HashSet<String>,
    keys: &[Key],
    remaining_presses: usize,
    current_display: &str,
) {
    let remaining_presses = remaining_presses - 1;
    for key in keys {
        let display = press_key(current_display, key);
        if remaining_presses == 0 {
            numbers.insert(display);
        } else {
            hit_next_key(numbers, keys, remaining_presses, &display);
        }
    }
}

fn part1(keys: &[Key]) -> usize {
    let mut numbers: HashSet<String> = HashSet::new();
    hit_next_key(&mut numbers, keys, 3, "0");
    numbers.iter().map(|s| s.parse::<usize>().unwrap()).sum()
}

fn part2(keys: &[Key]) -> usize {
    let mut numbers: HashSet<String> = HashSet::new();
    numbers.insert("0".to_string());

    let mut new_numbers: Vec<String> = Vec::new();
    let mut next_new_numbers: Vec<String> = Vec::new();
    new_numbers.push("0".to_string());

    while !new_numbers.is_empty() {
        next_new_numbers.clear();

        //for each new number, press each key...
        for number in &new_numbers {
            for key in keys {
                let next_candidate = press_key(number, key);
                //if the result is valid (4 chars or less) and we didn't see the result yet
                //then try it on the next round
                if next_candidate.len() <= 4 && !numbers.contains(&next_candidate) {
                    next_new_numbers.push(next_candidate.clone());
                    numbers.insert(next_candidate);
                }
            }
        }

        swap(&mut next_new_numbers, &mut new_numbers);
    }

    numbers.iter().map(|s| s.parse::<usize>().unwrap()).sum()
}

fn main() {
    let keys = utils::parse_lines(
        // "test-input.txt",
        "input.txt",
        (),
        parse_line,
        utils::second,
    )
    .unwrap()
    .remove(0);

    println!("{}", keys.iter().format(" "));
    println!("Part 1: {}", part1(&keys));
    println!("Part 2: {}", part2(&keys));
}
