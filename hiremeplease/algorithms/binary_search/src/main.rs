// Binary search finds a value in a *sorted* slice by repeatedly cutting the
// remaining search range in half. The sorted-input requirement is essential.
//
// A slice (&[i32]) is a borrowed view of a sequence. Borrowing lets this
// function inspect values without taking ownership or making a copy.
fn binary_search(sorted: &[i32], target: i32) -> Option<usize> {
    // `low` is included in the search range; `high` is excluded. This
    // half-open range [low, high) makes empty ranges easy to recognize.
    let mut low = 0;
    let mut high = sorted.len();

    while low < high {
        // This form avoids the possible overflow of (low + high) / 2.
        let middle = low + (high - low) / 2;
        let value = sorted[middle];

        if value == target {
            // Return the position wrapped in Some because the value exists.
            return Some(middle);
        } else if value < target {
            // Everything up to and including `middle` is too small.
            low = middle + 1;
        } else {
            // `middle` and everything after it are too large.
            high = middle;
        }
    }

    // There are no values left to inspect, so the target is absent.
    None
}

fn main() {
    let numbers = [2, 4, 7, 10, 13, 18, 21];

    // `{:?}` is Rust's debug-format placeholder; it prints Option clearly.
    println!("Search for 10: {:?}", binary_search(&numbers, 10));
    println!("Search for 8: {:?}", binary_search(&numbers, 8));

    // Binary search takes O(log n) comparisons and O(1) extra space.
}

#[cfg(test)]
mod tests {
    use super::binary_search;

    #[test]
    fn finds_present_values_and_handles_empty_input() {
        assert_eq!(binary_search(&[1, 3, 5, 7], 5), Some(2));
        assert_eq!(binary_search(&[1, 3, 5, 7], 2), None);
        assert_eq!(binary_search(&[], 2), None);
    }
}
