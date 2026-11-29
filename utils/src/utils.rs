use anyhow::Result;
use std::{
    fs::File,
    io::{self, BufRead},
};

pub fn parse_lines<C, T, R, ParseFunc, CollectFunc>(
    file_name: &str,
    parsing_context: C,
    parse_function: ParseFunc,
    collect_function: CollectFunc,
) -> Result<R>
where
    ParseFunc: Fn(&mut C, String) -> Result<T>,
    CollectFunc: Fn(C, Vec<T>) -> Result<R>,
{
    let file = File::open(file_name)?;
    let mut context = parsing_context;

    io::BufReader::new(file)
        .lines()
        .map(|line| parse_function(&mut context, line.unwrap()))
        .collect::<Result<Vec<T>>>()
        .map(|vec| collect_function(context, vec))?
}

pub fn first<T1, T2>(first: T1, _: T2) -> Result<T1> {
    Ok(first)
}

pub fn second<T1, T2>(_: T1, second: T2) -> Result<T2> {
    Ok(second)
}
