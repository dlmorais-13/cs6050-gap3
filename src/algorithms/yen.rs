use std::collections::HashSet;

use petgraph::{Direction, visit::EdgeRef};

use crate::algorithms::common::{
    Graph, build_shortest_path_tree, get_initialized_control_variables, relax_edge,
};

/// Yen's algorithm.
/// 
/// Implements both early termination and predictive order to reduce the number
/// of relaxation tentatives in the whole algorithm.
pub fn yen(graph: &Graph) -> Graph {
    // Initialize control variables.
    let (mut dist_node, mut prev_node) = get_initialized_control_variables(&graph);

    let g_plus = generate_g_plus_graph(graph);
    let g_minus = generate_g_minus_graph(graph);

    let mut changed = HashSet::new();

    // Initialize changed set with start node.
    changed.insert(graph.node_indices().next().unwrap());

    while !changed.is_empty() {
        let mut changed_first_iteration = HashSet::new();
        // Iterate over nodes in G+ in numerical order.
        for node in graph.node_indices() {
            if changed.contains(&node) || changed_first_iteration.contains(&node) {
                for edge in g_plus
                .edges_directed(node, Direction::Outgoing)
                .map(|e| e.id())
                {
                    if relax_edge(&g_plus, &edge, &mut dist_node, &mut prev_node) {
                        let (_, v) = g_plus.edge_endpoints(edge).unwrap();
                        changed_first_iteration.insert(v);
                    }
                }
            }
        }
        
        let mut changed_second_iteration = HashSet::new();
        // Iterate over nodes in G- in reverse numerical order.
        for node in graph.node_indices().rev() {
            if changed.contains(&node) || changed_second_iteration.contains(&node) {
                for edge in g_minus
                    .edges_directed(node, Direction::Outgoing)
                    .map(|e| e.id())
                {
                    if relax_edge(&g_minus, &edge, &mut dist_node, &mut prev_node) {
                        let (_, v) = g_minus.edge_endpoints(edge).unwrap();
                        changed_second_iteration.insert(v);
                    }
                }
            }
        }

        changed = changed_first_iteration.union(&changed_second_iteration).cloned().collect();
    }

    // Remove the edges that are not part of the shortest path tree.
    build_shortest_path_tree(&graph, &prev_node)
}

fn generate_g_plus_graph(graph: &Graph) -> Graph {
    let mut g_plus = graph.clone();
    g_plus.clear_edges();

    for edge in graph.edge_references() {
        if edge.source().index() < edge.target().index() {
            g_plus.add_edge(edge.source(), edge.target(), edge.weight().clone());
        }
    }

    g_plus
}

fn generate_g_minus_graph(graph: &Graph) -> Graph {
    let mut g_minus = graph.clone();
    g_minus.clear_edges();

    for edge in graph.edge_references() {
        if edge.source().index() > edge.target().index() {
            g_minus.add_edge(edge.source(), edge.target(), edge.weight().clone());
        }
    }
    
    g_minus
}
