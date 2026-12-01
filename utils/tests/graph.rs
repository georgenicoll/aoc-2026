use maplit::btreemap;
use utils::{Graph, Visit};

#[test]
fn empty_graph() {
    let graph: Graph<usize, String, u64> = Graph::new();

    assert_eq!(
        graph.to_string(),
        indoc::indoc! {"
        === Nodes (0) ===
        === Edges (0) ===
    "}
    )
}

#[test]
fn populated_graph() {
    let mut graph: Graph<usize, String, i32> = Graph::new();

    graph.add_node(1, "Id1".to_string());
    graph.add_node(2, "Id2".to_string());
    graph.add_node(3, "Id3".to_string());
    graph.add_node(4, "Id4".to_string());
    graph.add_node(5, "Id5".to_string());
    graph.add_node(6, "Id6".to_string());

    graph.add_edge(1, 2).unwrap();
    graph.add_edge_with_weight(2, 3, 22).unwrap();
    graph.add_edge(3, 4).unwrap();
    graph.add_edge(4, 5).unwrap();
    graph.add_edge(5, 6).unwrap();

    assert_eq!(
        graph.to_string(),
        indoc::indoc! {"
        === Nodes (6) ===
        1: Id1 -> 2[1]
        2: Id2 -> 3[22]
        3: Id3 -> 4[1]
        4: Id4 -> 5[1]
        5: Id5 -> 6[1]
        6: Id6 ->
        === Edges (5) ===
        (1, 2)[1]
        (2, 3)[22]
        (3, 4)[1]
        (4, 5)[1]
        (5, 6)[1]
    "}
    )
}

#[test]
fn get_node_and_edge_weight() {
    let mut graph: Graph<usize, String, i32> = Graph::new();

    graph.add_node(1, "Id1".to_string());
    graph.add_node(2, "Id2".to_string());
    graph.add_node(3, "Id3".to_string());
    graph.add_node(4, "Id4".to_string());

    graph.add_edge(1, 2).unwrap();
    graph.add_edge(1, 4).unwrap();
    graph.add_edge_with_weight(2, 3, 22).unwrap();

    let node = graph.get_node(&2).unwrap();
    assert_eq!(node.id, 2);
    assert_eq!(node.data, "Id2".to_string());
    assert_eq!(
        node.destinations,
        btreemap! {
            3 => 22,
        }
    );

    assert_eq!(graph.edge_weight(&1, &2), Some(1));
    assert_eq!(graph.edge_weight(&2, &3), Some(22));
    assert_eq!(graph.edge_weight(&9, &2), None);
}

fn visit(mut ctx: Vec<usize>, visiting: &Visit<usize, i8>, _data: &i64) -> Vec<usize> {
    ctx.push(visiting.id);
    ctx
}

#[test]
fn run_dfs() {
    let mut graph: Graph<usize, i64, i8> = Graph::new();
    graph.add_node(1, 100);
    graph.add_node(2, -200);
    graph.add_edge(1, 2).unwrap();

    let context: Vec<usize> = graph.dfs(Vec::new(), 1, visit);
    assert_eq!(context, vec![1, 2]);
}

#[test]
fn run_bfs() {
    let mut graph: Graph<usize, i64, i8> = Graph::new();
    graph.add_node(1, 100);
    graph.add_node(2, -200);
    graph.add_edge(1, 2).unwrap();

    let context: Vec<usize> = graph.bfs(Vec::new(), 1, visit);
    assert_eq!(context, vec![1, 2]);
}
