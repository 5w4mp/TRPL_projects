// Depth-first search (DFS) explores one path as far as it can before
// backtracking to explore another. As with BFS, this uses an adjacency list:
// graph[node] stores the indices of its neighbors.
fn depth_first_search(graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    if start >= graph.len() {
        return Vec::new();
    }

    let mut visited = vec![false; graph.len()];
    let mut order = Vec::new();
    // The helper shares mutable access to these collections rather than
    // returning a new copy at every recursive call.
    visit(graph, start, &mut visited, &mut order);
    order
}

fn visit(
    graph: &[Vec<usize>],
    node: usize,
    visited: &mut [bool],
    order: &mut Vec<usize>,
) {
    // Mark immediately so cycles cannot cause endless recursion.
    visited[node] = true;
    order.push(node);

    for &neighbor in &graph[node] {
        // Ignore invalid neighbor indices in case the input graph is malformed.
        if neighbor < graph.len() && !visited[neighbor] {
            visit(graph, neighbor, visited, order);
        }
    }
}

fn main() {
    // This undirected example is represented by listing each edge twice.
    let graph = vec![vec![1, 2], vec![0, 3, 4], vec![0], vec![1], vec![1]];

    println!("DFS from node 0: {:?}", depth_first_search(&graph, 0));
    // With these neighbor lists, DFS follows 0 -> 1 -> 3, then backtracks to 4.
    println!("Invalid start: {:?}", depth_first_search(&graph, 99));

    // DFS takes O(V + E) time for a graph with V nodes and E edges. Its
    // recursion can use O(V) call-stack space in the worst case.
}

#[cfg(test)]
mod tests {
    use super::depth_first_search;

    #[test]
    fn explores_a_path_before_backtracking() {
        let graph = vec![vec![1, 2], vec![0, 3], vec![0], vec![1]];
        assert_eq!(depth_first_search(&graph, 0), vec![0, 1, 3, 2]);
        assert!(depth_first_search(&graph, 8).is_empty());
    }
}
