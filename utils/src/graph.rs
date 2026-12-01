use anyhow::{anyhow, Result};
use std::fmt::Display;
use num_traits::Num;
use std::{collections::BTreeMap, hash::Hash};


type MapType<K, V> = BTreeMap<K, V>;

#[derive(Debug, PartialEq)]
pub struct Node<ID, T, W> {
    pub id: ID,
    pub destinations: MapType<ID, W>,
    pub data: T,
}

impl <ID, T, W> Node<ID, T, W> {
    fn new(id: ID, data: T) -> Self {
        Self { id, destinations: MapType::new(), data }
    }
}

impl <ID: Display, T: Display, W: Display> Display for Node<ID, T, W> {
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

impl <ID> Edge<ID> {
    fn new(start: ID, end: ID) -> Self {
        Self { start, end }
    }
}

impl <ID: Display> Display for Edge<ID> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.start, self.end)
    }
}

pub struct Graph<ID, T, W> {
    nodes: MapType<ID, Node<ID, T, W>>,
    edges: MapType<Edge<ID>, W>,
}

impl <ID: Eq + Hash + Clone + Ord + Display, T: Clone, W: Num + Copy> Graph<ID, T, W> {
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
        let node = self.nodes.get_mut(&start)
            .ok_or_else(|| anyhow!("No node found with id {start}"))?;
        node.destinations.insert(end.clone(), weight);
        self.edges.insert(Edge::new(start.clone(), end.clone()), weight);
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

}

impl <ID: Display, T: Display, W: Display> Display for Graph<ID, T, W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== Nodes ({}) ===", self.nodes.len())?;
        for (_, node) in &self.nodes {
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
        graph.add_edge_with_weight("A".to_string(), "C".to_string(), 3).unwrap();
        graph.add_edge("B".to_string(), "C".to_string()).unwrap();
        graph.add_edge_with_weight("B".to_string(), "A".to_string(), 5).unwrap();

        graph
    }

    #[test]
    fn simple_graph() {
        let graph = create_graph();

        let s = graph.to_string();
        assert_eq!(s, indoc::indoc! {"
            === Nodes (3) ===
            A: Data1 -> B[1] C[3]
            B: Data2 -> A[5] C[1]
            C: Data3 ->
            === Edges (4) ===
            (A, B)[1]
            (A, C)[3]
            (B, A)[5]
            (B, C)[1]
        "});
    }

    #[test]
    fn get_node() {
        let graph = create_graph();

        let node = graph.get_node(&"B".to_string()).unwrap();
        assert_eq!(node.id, "B".to_string());
        assert_eq!(node.data, "Data2".to_string());
        assert_eq!(node.destinations, btreemap!{
            "A".to_string() => 5,
            "C".to_string() => 1,
        });
        assert_eq!(graph.get_node(&"F".to_string()), None);
    }

    #[test]
    fn get_edge_weight() {
        let graph = create_graph();

        assert_eq!(graph.edge_weight(&"A".to_string(), &"B".to_string()), Some(1));
        assert_eq!(graph.edge_weight(&"A".to_string(), &"C".to_string()), Some(3));
        assert_eq!(graph.edge_weight(&"C".to_string(), &"F".to_string()), None);
    }

}