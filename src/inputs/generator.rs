use petgraph::graph::NodeIndex;
use rand::seq::SliceRandom;
use rand::{RngExt, SeedableRng, rngs::StdRng};

use crate::algorithms::common::Graph;

pub fn generate_input(size: usize) -> Graph {
    let mut rng = StdRng::seed_from_u64((size * 10) as u64);
    let num_nodes = 2u64.pow((size + 2) as u32) as usize;
    let edge_probability = 0.5;
    let seed = rng.random_range(10000..=20000);
    generate_random_graph(num_nodes, edge_probability, seed)
}

pub fn generate_random_graph(num_nodes: usize, edge_probability: f64, seed: u64) -> Graph {
    let mut rng = StdRng::seed_from_u64(seed);

    let mut g = Graph::new();
    let nodes: Vec<NodeIndex> = (0..num_nodes).map(|i| g.add_node(i.to_string())).collect();

    // Build a spanning tree from the first node forward to guarantee a single connected component.
    let mut shuffled_order: Vec<_> = g.node_indices().clone().collect();
    shuffled_order[1..].shuffle(&mut rng);

    // Add random edges to the graph.
    for (idx, n) in shuffled_order.iter().enumerate() {
        if idx + 1 < shuffled_order.len() {
            let other_node = &shuffled_order[idx + 1];
            let weight = rng.random_range(1..=10);
            g.add_edge(*n, *other_node, weight);
        }
    }

    for &n1 in &nodes {
        for &n2 in &nodes {
            if n1 != n2 && rng.random_bool(edge_probability) {
                let weight = rng.random_range(1..=10);
                g.add_edge(n1, n2, weight);
            }
        }
    }

    let connected_components = petgraph::algo::connected_components(&g);
    assert_eq!(connected_components, 1);

    g
}
