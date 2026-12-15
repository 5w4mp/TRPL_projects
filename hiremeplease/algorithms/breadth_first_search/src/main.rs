// Breadth-first search (BFS) visits a graph in layers: first the start node,
// then its neighbors, then the neighbors of those neighbors, and so on.
// This implementation uses an adjacency list: graph[node] contains the
// indices of all nodes directly reachable from `node`.
use std::collections::VecDeque;

fn breadth_first_search(graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    // Return an empty traversal instead of indexing beyond the graph if the
    // caller supplies an invalid starting node.
    if start >= graph.len() {
        return Vec::new();
    }

    let mut visited = vec![false; graph.len()];
    let mut order = Vec::new();
    // A queue is first-in, first-out. VecDeque provides efficient operations
    // at both ends, so we add at the back and remove from the front.
    let mut queue = VecDeque::new();

    visited[start] = true;
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        order.push(node);

        for &neighbor in &graph[node] {
            // Mark when enqueuing, not later, so a node cannot be queued twice.
            if neighbor < graph.len() && !visited[neighbor] {
                visited[neighbor] = true;
                queue.push_back(neighbor);
            }
        }
    }

    // Only nodes reachable from `start` are included. For an unweighted graph,
    // BFS also finds the fewest-edge path distances from the starting node.
    order
}

fn main() {
    // This graph has five nodes (0 through 4). Edges go in both directions.
    let graph = vec![
        vec![1, 2],    // 0 connects to 1 and 2
        vec![0, 3, 4],  // 1 connects to 0, 3, and 4
        vec![0, 4],    // 2 connects to 0 and 4
        vec![1],       // 3 connects to 1
        vec![1, 2],    // 4 connects to 1 and 2
    ];

    println!("BFS from node 0: {:?}", breadth_first_search(&graph, 0));
    // Expected order: [0, 1, 2, 3, 4] (neighbors follow listed order).
    println!("Invalid start: {:?}", breadth_first_search(&graph, 99));
}

#[cfg(test)]
mod tests {
    use super::breadth_first_search;

    #[test]
    fn visits_reachable_nodes_in_layers() {
        let graph = vec![vec![1, 2], vec![0, 3], vec![0], vec![1]];
        assert_eq!(breadth_first_search(&graph, 0), vec![0, 1, 2, 3]);
        assert!(breadth_first_search(&graph, 9).is_empty());
    }
}
