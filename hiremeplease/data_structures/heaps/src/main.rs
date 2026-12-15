use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    // A heap quickly gives access to one extreme value. Rust's BinaryHeap is a max-heap:
    // the largest item is at the top and pop() removes it.
    let mut largest_first = BinaryHeap::from([3, 10, 4, 1]);
    println!("Largest value: {:?}", largest_first.peek());
    println!("Remove largest: {:?}", largest_first.pop());

    // Reverse flips the ordering, making BinaryHeap behave like a min-heap.
    let smallest_first = BinaryHeap::from([Reverse(3), Reverse(10), Reverse(4), Reverse(1)]);
    println!(
        "Smallest value: {:?}",
        smallest_first.peek().map(|value| value.0)
    );

    println!(
        "Three largest values: {:?}",
        k_largest(&[7, 2, 9, 4, 1, 8], 3)
    );
    println!(
        "Third largest value: {:?}",
        kth_largest(&[7, 2, 9, 4, 1, 8], 3)
    );
    println!("Sorted using a heap: {:?}", heap_sort(&[5, 1, 4, 2, 3]));
}

// Return the k largest values in descending order.
// A min-heap of size k keeps only the best k candidates as we scan the input.
// Time is O(n log k), which is useful when k is much smaller than the input length.
fn k_largest(numbers: &[i32], k: usize) -> Vec<i32> {
    if k == 0 {
        return Vec::new();
    }

    let mut smallest_of_the_largest: BinaryHeap<Reverse<i32>> = BinaryHeap::new();

    for &number in numbers {
        smallest_of_the_largest.push(Reverse(number));
        if smallest_of_the_largest.len() > k {
            // The min-heap's top is the smallest kept value; discard it if we kept too many.
            smallest_of_the_largest.pop();
        }
    }

    // Pop gives ascending order from a min-heap; reverse it for descending output.
    let mut result: Vec<i32> = smallest_of_the_largest
        .into_iter()
        .map(|Reverse(number)| number)
        .collect();
    result.sort_unstable_by(|a, b| b.cmp(a));
    result
}

// Find the k-th largest value, counting duplicates as separate values.
// For example, [5, 5, 1] has 2nd-largest value 5. k is one-based, not zero-based.
fn kth_largest(numbers: &[i32], k: usize) -> Option<i32> {
    if k == 0 || k > numbers.len() {
        return None;
    }

    let mut candidates: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
    for &number in numbers {
        candidates.push(Reverse(number));
        if candidates.len() > k {
            candidates.pop();
        }
    }

    // The smallest number among the k largest is exactly the k-th largest.
    candidates.peek().map(|Reverse(number)| *number)
}

// Heap sort using Rust's standard max-heap. It returns a new sorted vector.
// This version is easy to understand; it uses O(n) extra space for the result.
fn heap_sort(numbers: &[i32]) -> Vec<i32> {
    let mut heap = BinaryHeap::from(numbers.to_vec());
    let mut sorted = Vec::with_capacity(numbers.len());

    while let Some(largest) = heap.pop() {
        sorted.push(largest);
    }

    sorted.reverse(); // Popping a max-heap gave descending order; reverse to ascending.
    sorted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_top_k_and_kth_largest() {
        assert_eq!(k_largest(&[7, 2, 9, 4, 1, 8], 3), vec![9, 8, 7]);
        assert_eq!(k_largest(&[5, 5, 1], 2), vec![5, 5]);
        assert_eq!(k_largest(&[1, 2], 0), Vec::<i32>::new());
        assert_eq!(kth_largest(&[7, 2, 9, 4, 1, 8], 3), Some(7));
        assert_eq!(kth_largest(&[5, 5, 1], 2), Some(5));
        assert_eq!(kth_largest(&[1, 2], 0), None);
        assert_eq!(kth_largest(&[1, 2], 3), None);
    }

    #[test]
    fn sorts_and_handles_empty_input() {
        assert_eq!(heap_sort(&[5, 1, 4, 2, 3]), vec![1, 2, 3, 4, 5]);
        assert_eq!(heap_sort(&[]), Vec::<i32>::new());
    }
}
