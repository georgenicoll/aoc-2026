use anyhow::{Result, anyhow, bail};
use num_traits::{Bounded, Num};
use priority_queue::PriorityQueue;
use std::cmp::{Ordering, Reverse};
use std::collections::VecDeque;
use std::fmt::Display;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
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

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

struct EdgeDetail<W> {
    weight: W,
    bi_directional: bool,
}

impl<W> EdgeDetail<W> {
    fn new(weight: W, bi_directional: bool) -> EdgeDetail<W> {
        EdgeDetail {
            weight,
            bi_directional,
        }
    }
}

pub struct Visit<ID, W> {
    pub id: ID,
    pub from: Option<ID>,
    pub distance: W,
}

impl<ID, W> Visit<ID, W> {
    fn new(id: ID, from: Option<ID>, distance: W) -> Visit<ID, W> {
        Visit { id, from, distance }
    }
}

#[derive(Default)]
pub struct Graph<ID, T, W> {
    nodes: MapType<ID, Node<ID, T, W>>,
    edges: MapType<Edge<ID>, EdgeDetail<W>>,
}

///Node is being visited
///
/// Parameters are:
///   context: mutable context reference, update as required,
///   visit: &Visit details - see [Visit] trait,
///   data: pointer to the associated node data
///
/// Return:
///   true: to continue processing,
///   false: to stop and return
///
type VisitFunc<CTX, ID, T, W> = fn(&mut CTX, &Visit<ID, W>, &T) -> bool;

impl<ID: Eq + Hash + Clone + Ord + Display, T: Clone, W: Num + Bounded + Copy + Ord>
    Graph<ID, T, W>
{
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

    fn add_edge_to_node(&mut self, start: ID, end: ID, weight: W) -> Result<()> {
        let node = self
            .nodes
            .get_mut(&start)
            .ok_or_else(|| anyhow!("No node found with id {start}"))?;
        node.destinations.insert(end.clone(), weight);
        Ok(())
    }

    ///Adds a bi-directional edge with a weight
    pub fn add_edge_with_weight(&mut self, start: ID, end: ID, weight: W) -> Result<()> {
        let (from, to) = match start.cmp(&end) {
            Ordering::Less => (start, end),
            Ordering::Greater => (end, start),
            Ordering::Equal => bail!("Unexpected edge from node to itself"),
        };

        self.add_edge_to_node(from.clone(), to.clone(), weight)?;
        self.add_edge_to_node(to.clone(), from.clone(), weight)?;
        self.edges.insert(
            Edge::new(from.clone(), to.clone()),
            EdgeDetail::new(weight, true),
        );

        Ok(())
    }

    ///Adds a directed edge with weight
    pub fn add_directed_edge_with_weight(&mut self, start: ID, end: ID, weight: W) -> Result<()> {
        self.add_edge_to_node(start.clone(), end.clone(), weight)?;
        self.edges.insert(
            Edge::new(start.clone(), end.clone()),
            EdgeDetail::new(weight, false),
        );

        Ok(())
    }

    ///Adds a bi-directional edge with weight 1
    pub fn add_edge(&mut self, start: ID, end: ID) -> Result<()> {
        self.add_edge_with_weight(start, end, W::one())
    }

    ///Adds a directed edge with weight 1
    pub fn add_directed_edge(&mut self, start: ID, end: ID) -> Result<()> {
        self.add_directed_edge_with_weight(start, end, W::one())
    }

    pub fn get_node(&self, id: &ID) -> Option<&Node<ID, T, W>> {
        self.nodes.get(id)
    }

    pub fn edge_weight(&self, start: &ID, end: &ID) -> Option<W> {
        self.get_node(start)
            .and_then(|node| node.destinations.get(end))
            .copied()
    }

    pub fn dfs<CTX>(&self, context: CTX, start: ID, visit: VisitFunc<CTX, ID, T, W>) -> CTX {
        let mut stack: Vec<Visit<ID, W>> = Vec::new();
        let mut visited: HashSet<ID> = HashSet::new();
        let mut ctx = context;

        stack.push(Visit::new(start, None, W::zero()));

        while let Some(visiting) = stack.pop() {
            if visited.insert(visiting.id.clone()) {
                let node = self.get_node(&visiting.id).unwrap();

                if !visit(&mut ctx, &visiting, &node.data) {
                    break;
                }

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

    pub fn bfs<CTX>(&self, context: CTX, start: ID, visit: VisitFunc<CTX, ID, T, W>) -> CTX {
        let mut queue: VecDeque<Visit<ID, W>> = VecDeque::new();
        let mut visited: HashSet<ID> = HashSet::new();
        let mut ctx = context;

        visited.insert(start.clone());
        queue.push_back(Visit::new(start, None, W::zero()));

        while let Some(visiting) = queue.pop_front() {
            let node = self.get_node(&visiting.id).unwrap();

            if !visit(&mut ctx, &visiting, &node.data) {
                break;
            }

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

    ///Dijkstra
    /// Return a map of all of the distances from the start node (won't contain a node if it didn't get visited)
    pub fn dijkstra<CTX>(&self, context: CTX, start: ID, visit: VisitFunc<CTX, ID, T, W>) -> CTX {
        let mut ctx = context;
        let mut visited_from: HashMap<ID, ID> = HashMap::new();

        //All nodes get MAX for start
        let mut unvisited: PriorityQueue<ID, Reverse<W>> =
            self.nodes.keys().fold(PriorityQueue::new(), |mut acc, id| {
                acc.push(id.clone(), Reverse(W::max_value()));
                acc
            });
        //Except start which gets 0
        unvisited.change_priority(&start, Reverse(W::zero()));

        //Visit all of the nodes picking the one with the lowest distance each time
        while let Some((current, Reverse(distance))) = unvisited.pop() {
            if distance == W::max_value() {
                //unreachable - we can stop, we've added all of the nodes we can reach
                break;
            }
            if let Some(node) = self.nodes.get(&current) {
                //visit the node - we pass the distance from the start in the visit
                if !visit(
                    &mut ctx,
                    &Visit::new(
                        current.clone(),
                        visited_from.get(&current).cloned(),
                        distance,
                    ),
                    &node.data,
                ) {
                    break;
                }

                for (neighbour, distance_to_neighbour) in &node.destinations {
                    //If we haven't yet visited this one and it's distance to get here is less than what we already have then update to this distance
                    if let Some(Reverse(recorded_distance)) = unvisited.get_priority(neighbour) {
                        let distance_through_current = distance + *distance_to_neighbour;
                        if distance_through_current < *recorded_distance {
                            unvisited.change_priority(neighbour, Reverse(distance_through_current));
                            visited_from.insert(neighbour.clone(), current.clone());
                        }
                    }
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
        for (edge, details) in &self.edges {
            let directed = if details.bi_directional {
                ""
            } else {
                " directed"
            };
            writeln!(f, "{}[{}{}]", edge, details.weight, directed)?;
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
            A: Data1 -> B[5] C[3]
            B: Data2 -> A[5] C[1]
            C: Data3 -> A[3] B[1]
            === Edges (3) ===
            (A, B)[5]
            (A, C)[3]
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
            Some(5)
        );
        assert_eq!(
            graph.edge_weight(&"B".to_string(), &"A".to_string()),
            Some(5)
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
    struct Visitation<T, W>(usize, Option<usize>, T, W);

    struct Context<T, W> {
        visited: Vec<Visitation<T, W>>,
    }

    fn visit<T: Copy, W: Copy>(
        ctx: &mut Context<T, W>,
        visiting: &Visit<usize, W>,
        data: &T,
    ) -> bool {
        ctx.visited.push(Visitation(
            visiting.id,
            visiting.from,
            *data,
            visiting.distance,
        ));
        true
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

    fn dijkstra_graph() -> Graph<usize, usize, usize> {
        let mut graph: Graph<usize, usize, usize> = Graph::new();

        graph.add_node(1, 1);
        graph.add_node(2, 2);
        graph.add_node(3, 3);
        graph.add_node(4, 4);
        graph.add_node(5, 5);
        graph.add_node(6, 6);
        graph.add_node(7, 7);

        graph.add_edge(1, 2).unwrap();
        graph.add_edge_with_weight(1, 3, 9).unwrap();
        graph.add_edge_with_weight(1, 6, 14).unwrap();
        graph.add_edge_with_weight(2, 3, 10).unwrap();
        graph.add_edge_with_weight(2, 4, 15).unwrap();
        graph.add_edge_with_weight(3, 4, 11).unwrap();
        graph.add_edge_with_weight(3, 6, 2).unwrap();
        graph.add_edge_with_weight(4, 5, 6).unwrap();
        graph.add_edge_with_weight(5, 6, 9).unwrap();

        graph
    }

    #[test]
    fn run_dijkstra() {
        let graph = dijkstra_graph();

        let context = graph.dijkstra(
            Context {
                visited: Vec::new(),
            },
            1,
            visit,
        );

        assert_eq!(
            context.visited,
            vec![
                Visitation(1, None, 1, 0),
                Visitation(2, Some(1), 2, 1),
                Visitation(3, Some(1), 3, 9),
                Visitation(6, Some(3), 6, 11),
                Visitation(4, Some(2), 4, 16),
                Visitation(5, Some(6), 5, 20),
            ],
        )
    }

    #[test]
    fn run_dijkstra_find_shortest_path() {
        let graph = dijkstra_graph();

        let context = graph.dijkstra(
            Context {
                visited: Vec::new(),
            },
            1,
            |ctx, visiting, data| {
                ctx.visited.push(Visitation(
                    visiting.id,
                    visiting.from,
                    *data,
                    visiting.distance,
                ));
                visiting.id != 6
            },
        );

        assert_eq!(
            context.visited,
            vec![
                Visitation(1, None, 1, 0),
                Visitation(2, Some(1), 2, 1),
                Visitation(3, Some(1), 3, 9),
                Visitation(6, Some(3), 6, 11),
            ],
        )
    }
}
