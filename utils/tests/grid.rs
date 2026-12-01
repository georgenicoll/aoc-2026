use utils::GridBuilder;

#[test]
fn build_grid_using_builder() {
    let mut builder = GridBuilder::new();
    builder.add_row(vec![1, 2]).unwrap();
    builder.add_row([3, 4]).unwrap();
    builder.add_row(vec![5, 6].into_iter()).unwrap();

    let grid = builder.build().expect("Failed to build grid");
    assert_eq!(grid.width(), 2);
    assert_eq!(grid.height(), 3);
    assert_eq!(grid.get(0, 0).unwrap(), 1);
    assert_eq!(grid.get_i(0isize, 1isize).unwrap(), 2);
    assert_eq!(grid.get(1, 0).unwrap(), 3);
    assert_eq!(grid.get(1, 1).unwrap(), 4);
    assert_eq!(grid.get(2, 0).unwrap(), 5);
    assert_eq!(grid.get(2, 1).unwrap(), 6);
}

#[test]
fn build_mutable_grid() {
    let mut builder = GridBuilder::new();
    builder.add_row(vec![1, 2]).unwrap();
    builder.add_row([3, 4]).unwrap();
    builder.add_row(vec![5, 6].into_iter()).unwrap();

    let mut grid = builder.build().expect("Failed to build grid");
    grid.set(0, 1, 12).unwrap();
    grid.set_i(2isize, 0isize, 15).unwrap();
    assert_eq!(grid.get(0, 0).unwrap(), 1);
    assert_eq!(grid.get_i(0isize, 1isize).unwrap(), 12);
    assert_eq!(grid.get(1, 0).unwrap(), 3);
    assert_eq!(grid.get(1, 1).unwrap(), 4);
    assert_eq!(grid.get(2, 0).unwrap(), 15);
    assert_eq!(grid.get(2, 1).unwrap(), 6);
}

#[test]
fn grid_display() {
    let mut builder = GridBuilder::new();
    builder.add_row(vec![1, 2]).unwrap();
    builder.add_row([3, 4]).unwrap();
    builder.add_row(vec![5, 6].into_iter()).unwrap();

    let grid = builder.build().expect("Failed to build grid");
    assert_eq!(
        grid.to_string(),
        indoc::indoc! {"
        1 2
        3 4
        5 6
    "}
    );
}

#[test]
fn grid_display_with_item_format() {
    let mut builder = GridBuilder::new();
    builder.add_row(vec![1, 2]).unwrap();
    builder.add_row([3, 4]).unwrap();
    builder.add_row(vec![5, 6].into_iter()).unwrap();

    let grid = builder.build().expect("Failed to build grid");
    assert_eq!(
        grid.to_string_with_item_format(|item| format!("{item:02}")),
        indoc::indoc! {"
        01 02
        03 04
        05 06
    "}
    );
}
