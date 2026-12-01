use anyhow::{Result, anyhow};
use num_traits::Num;
use std::collections::VecDeque;
use std::fmt::Display;
use std::{
    collections::{BTreeMap, HashSet},
    hash::Hash,
};

type MapType<K, V> = BTreeMap<K, V>;

#[derive(Debug, PartialEq)]
pub struct Node<ID, T, W> {
    pub id: ID,
    pub destinations: MapType<ID, W>,
    pub data: T,
}

impl<ID, T, W> Node<ID, T, W> {
    fn new(id: ID, data: T) -> Self {
        Self {
            id,
            destinations: MapType::new(),
            data,
        }
    }
}

impl<ID: Display, T: Display, W: Display> Display for Node<ID, T, W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} ->", self.id, self.data)?;
        for (destination, weight) in &self.destinations {
            write!(f, " {}[{}]", destination, weight)?;
        }
        Ok(())
    }
}

#[derive(Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
struct Edge<ID> {
    start: ID,
    end: ID,
}

impl<ID> Edge<ID> {
    fn new(start: ID, end: ID) -> Self {
        Self { start, end }
    }
}

impl<ID: Display> Display for Edge<ID> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.start, self.end)
    }
}

pub struct Visit<ID, W> {
    pub id: ID,
    pub from: Option<ID>,
    pub weight: W,
}

impl<ID, W> Visit<ID, W> {
    fn new(id: ID, from: Option<ID>, weight: W) -> Visit<ID, W> {
        Visit { id, from, weight }
    }
}

#[derive(Default)]
pub struct Graph<ID, T, W> {
    nodes: MapType<ID, Node<ID, T, W>>,
    edges: MapType<Edge<ID>, W>,
}

impl<ID: Eq + Hash + Clone + Ord + Display, T: Clone, W: Num + Copy> Graph<ID, T, W> {
    pub fn new() -> Self {
        Self {
            nodes: MapType::new(),
            edges: MapType::new(),
        }
    }

    pub fn add_node(&mut self, id: ID, data: T) {
        let node = Node::new(id.clone(), data);
        self.nodes.insert(id.clone(), node);
    }

    pub fn add_edge_with_weight(&mut self, start: ID, end: ID, weight: W) -> Result<()> {
        let node = self
            .nodes
            .get_mut(&start)
            .ok_or_else(|| anyhow!("No node found with id {start}"))?;
        node.destinations.insert(end.clone(), weight);
        self.edges
            .insert(Edge::new(start.clone(), end.clone()), weight);
        Ok(())
    }

    pub fn add_edge(&mut self, start: ID, end: ID) -> Result<()> {
        self.add_edge_with_weight(start, end, W::one())
    }

    pub fn get_node(&self, id: &ID) -> Option<&Node<ID, T, W>> {
        self.nodes.get(id)
    }

    pub fn edge_weight(&self, start: &ID, end: &ID) -> Option<W> {
        let edge = Edge::new(start.clone(), end.clone());
        self.edges.get(&edge).copied()
    }

    pub fn dfs<CTX>(
        &self,
        context: CTX,
        start: ID,
        visit: fn(CTX, &Visit<ID, W>, &T) -> CTX,
    ) -> CTX {
        let mut stack: Vec<Visit<ID, W>> = Vec::new();
        let mut visited: HashSet<ID> = HashSet::new();
        let mut ctx = context;

        stack.push(Visit::new(start, None, W::zero()));

        while let Some(visiting) = stack.pop() {
            if visited.insert(visiting.id.clone()) {
                let node = self.get_node(&visiting.id).unwrap();

                ctx = visit(ctx, &visiting, &node.data);

                for (key, edge_weight) in node.destinations.iter().rev() {
                    stack.push(Visit::new(
                        key.clone(),
                        Some(visiting.id.clone()),
                        *edge_weight,
                    ));
                }
            }
        }

        ctx
    }

    pub fn bfs<CTX>(
        &self,
        context: CTX,
        start: ID,
        visit: fn(CTX, &Visit<ID, W>, &T) -> CTX,
    ) -> CTX {
        let mut queue: VecDeque<Visit<ID, W>> = VecDeque::new();
        let mut visited: HashSet<ID> = HashSet::new();
        let mut ctx = context;

        visited.insert(start.clone());
        queue.push_back(Visit::new(start, None, W::zero()));

        while !queue.is_empty() {
            let visiting = queue.pop_front().unwrap();

            let node = self.get_node(&visiting.id).unwrap();

            ctx = visit(ctx, &visiting, &node.data);

            for (key, edge_weight) in node.destinations.iter() {
                if visited.insert(key.clone()) {
                    queue.push_back(Visit::new(
                        key.clone(),
                        Some(visiting.id.clone()),
                        *edge_weight,
                    ));
                }
            }
        }

        ctx
    }
}

impl<ID: Display, T: Display, W: Display> Display for Graph<ID, T, W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== Nodes ({}) ===", self.nodes.len())?;
        for node in self.nodes.values() {
            writeln!(f, "{}", node)?;
        }
        writeln!(f, "=== Edges ({}) ===", self.edges.len())?;
        for (edge, weight) in &self.edges {
            writeln!(f, "{}[{}]", edge, weight)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use maplit::btreemap;

    fn create_graph() -> Graph<String, String, i8> {
        let mut graph: Graph<String, String, i8> = Graph::new();
        graph.add_node("A".to_string(), "Data1".to_string());
        graph.add_node("B".to_string(), "Data2".to_string());
        graph.add_node("C".to_string(), "Data3".to_string());

        graph.add_edge("A".to_string(), "B".to_string()).unwrap();
        graph
            .add_edge_with_weight("A".to_string(), "C".to_string(), 3)
            .unwrap();
        graph.add_edge("B".to_string(), "C".to_string()).unwrap();
        graph
            .add_edge_with_weight("B".to_string(), "A".to_string(), 5)
            .unwrap();

        graph
    }

    #[test]
    fn simple_graph() {
        let graph = create_graph();

        let s = graph.to_string();
        assert_eq!(
            s,
            indoc::indoc! {"
            === Nodes (3) ===
            A: Data1 -> B[1] C[3]
            B: Data2 -> A[5] C[1]
            C: Data3 ->
            === Edges (4) ===
            (A, B)[1]
            (A, C)[3]
            (B, A)[5]
            (B, C)[1]
        "}
        );
    }

    #[test]
    fn get_node() {
        let graph = create_graph();

        let node = graph.get_node(&"B".to_string()).unwrap();
        assert_eq!(node.id, "B".to_string());
        assert_eq!(node.data, "Data2".to_string());
        assert_eq!(
            node.destinations,
            btreemap! {
                "A".to_string() => 5,
                "C".to_string() => 1,
            }
        );
        assert_eq!(graph.get_node(&"F".to_string()), None);
    }

    #[test]
    fn get_edge_weight() {
        let graph = create_graph();

        assert_eq!(
            graph.edge_weight(&"A".to_string(), &"B".to_string()),
            Some(1)
        );
        assert_eq!(
            graph.edge_weight(&"A".to_string(), &"C".to_string()),
            Some(3)
        );
        assert_eq!(graph.edge_weight(&"C".to_string(), &"F".to_string()), None);
    }

    fn search_graph() -> Graph<usize, i64, i8> {
        let mut graph: Graph<usize, i64, i8> = Graph::new();

        graph.add_node(1, 100);
        graph.add_node(2, -200);
        graph.add_node(3, 300);
        graph.add_node(4, -400);
        graph.add_node(5, 500);
        graph.add_node(6, -600);

        graph.add_edge(1, 2).unwrap();
        graph.add_edge_with_weight(2, 3, 2).unwrap();
        graph.add_edge_with_weight(3, 4, 8).unwrap();
        graph.add_edge(3, 5).unwrap();
        graph.add_edge_with_weight(4, 6, 3).unwrap();

        graph
    }

    #[derive(Debug, PartialEq)]
    struct Visitation(usize, Option<usize>, i64, i8);

    struct Context {
        visited: Vec<Visitation>,
    }

    fn visit(mut ctx: Context, visiting: &Visit<usize, i8>, data: &i64) -> Context {
        ctx.visited.push(Visitation(
            visiting.id,
            visiting.from,
            *data,
            visiting.weight,
        ));
        ctx
    }

    #[test]
    fn run_dfs() {
        let graph = search_graph();

        let context = graph.dfs(
            Context {
                visited: Vec::new(),
            },
            1,
            visit,
        );
        assert_eq!(
            context.visited,
            vec![
                Visitation(1, None, 100, 0),
                Visitation(2, Some(1), -200, 1),
                Visitation(3, Some(2), 300, 2),
                Visitation(4, Some(3), -400, 8),
                Visitation(6, Some(4), -600, 3),
                Visitation(5, Some(3), 500, 1),
            ]
        );
    }

    #[test]
    fn run_bfs() {
        let graph = search_graph();

        let context = graph.bfs(
            Context {
                visited: Vec::new(),
            },
            1,
            visit,
        );
        assert_eq!(
            context.visited,
            vec![
                Visitation(1, None, 100, 0),
                Visitation(2, Some(1), -200, 1),
                Visitation(3, Some(2), 300, 2),
                Visitation(4, Some(3), -400, 8),
                Visitation(5, Some(3), 500, 1),
                Visitation(6, Some(4), -600, 3),
            ]
        );
    }
}
