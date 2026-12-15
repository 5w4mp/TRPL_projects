use std::collections::VecDeque;

// This graph uses an adjacency list: for each vertex, store the vertices next to it.
// Example: adjacency[2] == [0, 3] means vertex 2 is connected to vertices 0 and 3.
// This implementation is for an UNDIRECTED graph, so every edge is stored both ways.
#[derive(Debug, Default)]
struct Graph {
    adjacency: Vec<Vec<usize>>,
}

impl Graph {
    // Create vertices numbered 0 through vertex_count - 1, with no edges yet.
    fn new(vertex_count: usize) -> Self {
        Self {
            adjacency: vec![Vec::new(); vertex_count],
        }
    }

    fn vertex_count(&self) -> usize {
        self.adjacency.len()
    }

    // Connect two vertices. Return false if either vertex number is out of range.
    // Duplicate edges are ignored so they do not confuse cycle detection.
    fn add_edge(&mut self, first: usize, second: usize) -> bool {
        if first >= self.vertex_count() || second >= self.vertex_count() {
            return false;
        }

        if !self.adjacency[first].contains(&second) {
            self.adjacency[first].push(second);
        }
        if !self.adjacency[second].contains(&first) {
            self.adjacency[second].push(first);
        }
        true
    }

    // Breadth-first search visits nearby vertices first. It is also the basis for
    // finding shortest paths when every edge has the same cost.
    fn breadth_first_search(&self, start: usize) -> Vec<usize> {
        if start >= self.vertex_count() {
            return Vec::new();
        }

        let mut visited = vec![false; self.vertex_count()];
        let mut queue = VecDeque::new();
        let mut order = Vec::new();
        visited[start] = true;
        queue.push_back(start);

        while let Some(vertex) = queue.pop_front() {
            order.push(vertex);
            for &neighbor in &self.adjacency[vertex] {
                if !visited[neighbor] {
                    visited[neighbor] = true; // Mark on enqueue to prevent duplicates.
                    queue.push_back(neighbor);
                }
            }
        }

        order
    }

    // Depth-first search follows one path as far as it can before backtracking.
    // A Vec is used as a stack, so this version does not use recursive function calls.
    fn depth_first_search(&self, start: usize) -> Vec<usize> {
        if start >= self.vertex_count() {
            return Vec::new();
        }

        let mut visited = vec![false; self.vertex_count()];
        let mut stack = vec![start];
        let mut order = Vec::new();

        while let Some(vertex) = stack.pop() {
            if visited[vertex] {
                continue;
            }
            visited[vertex] = true;
            order.push(vertex);

            // Reverse pushes so the first listed neighbor is visited first.
            for &neighbor in self.adjacency[vertex].iter().rev() {
                if !visited[neighbor] {
                    stack.push(neighbor);
                }
            }
        }

        order
    }

    // Count connected groups, including isolated vertices (vertices with no edges).
    fn connected_components(&self) -> Vec<Vec<usize>> {
        let mut visited = vec![false; self.vertex_count()];
        let mut components = Vec::new();

        for start in 0..self.vertex_count() {
            if visited[start] {
                continue;
            }

            let mut component = Vec::new();
            let mut stack = vec![start];
            visited[start] = true;
            while let Some(vertex) = stack.pop() {
                component.push(vertex);
                for &neighbor in &self.adjacency[vertex] {
                    if !visited[neighbor] {
                        visited[neighbor] = true;
                        stack.push(neighbor);
                    }
                }
            }
            components.push(component);
        }

        components
    }

    // In an undirected graph, a cycle exists if a visited neighbor is not the
    // vertex we just came from. The parent exception avoids calling a normal edge a cycle.
    fn has_cycle(&self) -> bool {
        let mut visited = vec![false; self.vertex_count()];

        for start in 0..self.vertex_count() {
            if !visited[start] && cycle_from(self, start, None, &mut visited) {
                return true;
            }
        }

        false
    }

    // Return the shortest path as a list of vertex numbers, or None if unreachable.
    // Since all edges are treated equally, BFS finds the path with the fewest edges.
    fn shortest_path(&self, start: usize, goal: usize) -> Option<Vec<usize>> {
        if start >= self.vertex_count() || goal >= self.vertex_count() {
            return None;
        }

        let mut visited = vec![false; self.vertex_count()];
        let mut previous = vec![None; self.vertex_count()];
        let mut queue = VecDeque::new();
        visited[start] = true;
        queue.push_back(start);

        while let Some(vertex) = queue.pop_front() {
            if vertex == goal {
                break;
            }
            for &neighbor in &self.adjacency[vertex] {
                if !visited[neighbor] {
                    visited[neighbor] = true;
                    previous[neighbor] = Some(vertex); // Remember how we reached this vertex.
                    queue.push_back(neighbor);
                }
            }
        }

        if !visited[goal] {
            return None;
        }

        // Walk backwards from the goal using previous links, then reverse to get start -> goal.
        let mut path = vec![goal];
        let mut current = goal;
        while current != start {
            current = previous[current]?;
            path.push(current);
        }
        path.reverse();
        Some(path)
    }
}

// Recursive helper explores one connected region and knows which edge led to this vertex.
fn cycle_from(graph: &Graph, vertex: usize, parent: Option<usize>, visited: &mut [bool]) -> bool {
    visited[vertex] = true;

    for &neighbor in &graph.adjacency[vertex] {
        if !visited[neighbor] {
            if cycle_from(graph, neighbor, Some(vertex), visited) {
                return true;
            }
        } else if Some(neighbor) != parent {
            return true;
        }
    }

    false
}

fn main() {
    let mut graph = Graph::new(6);
    // Edges: 0-1, 0-2, 1-3, 2-3, and 4-5. Vertices 0..3 form a cycle;
    // vertices 4..5 are another connected component.
    for (first, second) in [(0, 1), (0, 2), (1, 3), (2, 3), (4, 5)] {
        graph.add_edge(first, second);
    }

    println!("BFS from 0: {:?}", graph.breadth_first_search(0));
    println!("DFS from 0: {:?}", graph.depth_first_search(0));
    println!("Connected components: {:?}", graph.connected_components());
    println!("Has a cycle: {}", graph.has_cycle());
    println!("Shortest path from 0 to 3: {:?}", graph.shortest_path(0, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traverses_and_finds_shortest_path() {
        let mut graph = Graph::new(5);
        for (first, second) in [(0, 1), (0, 2), (1, 3), (2, 3)] {
            assert!(graph.add_edge(first, second));
        }

        assert_eq!(graph.breadth_first_search(0), vec![0, 1, 2, 3]);
        assert_eq!(graph.depth_first_search(0), vec![0, 1, 3, 2]);
        assert_eq!(graph.shortest_path(0, 3), Some(vec![0, 1, 3]));
        assert_eq!(graph.shortest_path(0, 4), None);
        assert_eq!(graph.shortest_path(9, 0), None);
    }

    #[test]
    fn finds_components_cycles_and_bad_edges() {
        let mut graph = Graph::new(6);
        graph.add_edge(0, 1);
        graph.add_edge(1, 2);
        graph.add_edge(3, 4);
        assert_eq!(graph.connected_components().len(), 3); // Includes isolated vertex 5.
        assert!(!graph.has_cycle());

        graph.add_edge(2, 0);
        assert!(graph.has_cycle());
        assert!(!graph.add_edge(0, 99));
        assert!(graph.breadth_first_search(99).is_empty());
    }

    #[test]
    fn same_vertex_has_one_vertex_shortest_path() {
        let graph = Graph::new(1);
        assert_eq!(graph.shortest_path(0, 0), Some(vec![0]));
    }
}
