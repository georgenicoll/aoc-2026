use anyhow::Result;
use regex::Regex;
use std::sync::LazyLock;


static LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());

fn parse_line(context: &mut utils::GridBuilder<i32>, line: String) -> Result<()> {
    let nums = LINE_RE
        .find_iter(&line)
        .map(|m| {
            m.as_str().trim().parse::<i32>()
        })
        .collect::<Result<Vec<i32>, _>>()?;
    context.add_row(nums).map(|_| ())
}

fn collect_grid(context: utils::GridBuilder<i32>, _vec: Vec<()>) -> utils::Grid<i32> {
    context.build().unwrap()
}

fn main() {
    let grid = utils::parse_lines(
        "test-input.txt",
        utils::GridBuilder::new(),
        parse_line,
        collect_grid,
    ).unwrap();

    println!("{}", grid.to_string_with_item_format(|item| format!("{item:02}")));
}
