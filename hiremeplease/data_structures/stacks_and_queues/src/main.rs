use std::collections::VecDeque;

fn main() {
    // A stack is last-in, first-out (LIFO): the newest item comes back out first.
    // Vec already provides the right operations: push adds to the top, pop removes it.
    let mut stack = Vec::new();
    stack.push("first");
    stack.push("second");
    println!("Pop from stack: {:?}", stack.pop());

    // A queue is first-in, first-out (FIFO): the oldest item comes out first.
    // VecDeque is a double-ended queue; pushing and popping at either end are efficient.
    let mut queue = VecDeque::new();
    queue.push_back("first"); // New items join at the back.
    queue.push_back("second");
    println!("Pop from queue: {:?}", queue.pop_front()); // Oldest item leaves the front.

    println!("Parentheses valid: {}", is_valid_parentheses("{[()] }"));
    println!(
        "Next greater values: {:?}",
        next_greater_values(&[2, 1, 2, 4, 3])
    );
    println!(
        "BFS order: {:?}",
        breadth_first_order(&[vec![1, 2], vec![0, 3], vec![0], vec![1]], 0)
    );

    let mut minimums = MinStack::new();
    minimums.push(5);
    minimums.push(2);
    minimums.push(4);
    println!("Minimum right now: {:?}", minimums.minimum());
    minimums.pop();
    println!("Minimum after pop: {:?}", minimums.minimum());
}

// Check whether (), [], and {} are correctly opened, closed, and nested.
// A stack works because the most recently opened bracket must close first.
fn is_valid_parentheses(text: &str) -> bool {
    let mut open_brackets = Vec::new();

    for character in text.chars() {
        match character {
            '(' | '[' | '{' => open_brackets.push(character),
            ')' | ']' | '}' => {
                // If there is no opening bracket to match, this closing one is invalid.
                let Some(opening) = open_brackets.pop() else {
                    return false;
                };
                let matches = matches!((opening, character), ('(', ')') | ('[', ']') | ('{', '}'));
                if !matches {
                    return false;
                }
            }
            // Spaces and other characters are ignored; remove this arm if input must be brackets only.
            _ => {}
        }
    }

    // Any leftover opening bracket was never closed.
    open_brackets.is_empty()
}

// For each number, find the first larger number to its right, or None if absent.
// The stack stores indexes whose answer has not been found yet. Each index is pushed
// and popped at most once, so this is O(n), rather than checking every pair in O(n^2).
fn next_greater_values(numbers: &[i32]) -> Vec<Option<i32>> {
    let mut answers = vec![None; numbers.len()];
    let mut waiting_indexes: Vec<usize> = Vec::new();

    for (index, &number) in numbers.iter().enumerate() {
        // This number answers the question for every smaller number waiting on the stack top.
        while let Some(&previous_index) = waiting_indexes.last() {
            if numbers[previous_index] >= number {
                break;
            }
            waiting_indexes.pop();
            answers[previous_index] = Some(number);
        }
        waiting_indexes.push(index);
    }

    answers
}

// A simple breadth-first traversal. The queue visits all neighbors at distance 1,
// then distance 2, and so on. Vertices here are represented by indexes 0..graph.len().
fn breadth_first_order(graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    if start >= graph.len() {
        return Vec::new();
    }

    let mut visited = vec![false; graph.len()];
    let mut queue = VecDeque::new();
    let mut order = Vec::new();
    visited[start] = true; // Mark when enqueued so the same vertex is not queued twice.
    queue.push_back(start);

    while let Some(vertex) = queue.pop_front() {
        order.push(vertex);
        for &neighbor in &graph[vertex] {
            if neighbor < graph.len() && !visited[neighbor] {
                visited[neighbor] = true;
                queue.push_back(neighbor);
            }
        }
    }

    order
}

// A stack that can report its minimum value in O(1) time.
// For each pushed value, store both that value and the smallest value seen so far.
#[derive(Debug, Default)]
struct MinStack {
    values_and_minimums: Vec<(i32, i32)>,
}

impl MinStack {
    fn new() -> Self {
        Self::default()
    }

    fn push(&mut self, value: i32) {
        // The new minimum is either this value or the previous minimum, whichever is smaller.
        let minimum = self
            .values_and_minimums
            .last()
            .map_or(value, |&(_, old_minimum)| value.min(old_minimum));
        self.values_and_minimums.push((value, minimum));
    }

    fn pop(&mut self) -> Option<i32> {
        // map extracts the value but leaves None as None for an empty stack.
        self.values_and_minimums.pop().map(|(value, _)| value)
    }

    fn top(&self) -> Option<i32> {
        self.values_and_minimums.last().map(|&(value, _)| value)
    }

    fn minimum(&self) -> Option<i32> {
        self.values_and_minimums.last().map(|&(_, minimum)| minimum)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_brackets() {
        assert!(is_valid_parentheses("{[()]}"));
        assert!(is_valid_parentheses(""));
        assert!(!is_valid_parentheses("([)]"));
        assert!(!is_valid_parentheses("(("));
    }

    #[test]
    fn finds_next_greater_values() {
        assert_eq!(
            next_greater_values(&[2, 1, 2, 4, 3]),
            vec![Some(4), Some(2), Some(4), None, None]
        );
        assert_eq!(next_greater_values(&[]), Vec::<Option<i32>>::new());
    }

    #[test]
    fn min_stack_tracks_minimum_after_pops() {
        let mut stack = MinStack::new();
        assert_eq!(stack.pop(), None);
        stack.push(3);
        stack.push(1);
        stack.push(2);
        assert_eq!(stack.top(), Some(2));
        assert_eq!(stack.minimum(), Some(1));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.pop(), Some(1));
        assert_eq!(stack.minimum(), Some(3));
    }

    #[test]
    fn breadth_first_search_uses_queue_order() {
        let graph = vec![vec![1, 2], vec![0, 3], vec![0], vec![1]];
        assert_eq!(breadth_first_order(&graph, 0), vec![0, 1, 2, 3]);
        assert_eq!(breadth_first_order(&graph, 9), Vec::<usize>::new());
    }
}
