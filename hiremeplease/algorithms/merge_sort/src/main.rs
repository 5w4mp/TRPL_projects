// Merge sort is a divide-and-conquer sorting algorithm:
// 1. Split the input into two halves.
// 2. Sort each half recursively.
// 3. Merge the two sorted halves into one sorted result.
//
// This beginner-friendly version returns a new Vec<i32>, leaving the input
// slice unchanged. A slice is a borrowed view; Vec owns its growable data.
fn merge_sort(values: &[i32]) -> Vec<i32> {
    // A one-element (or empty) list is already sorted. `to_vec` makes the
    // owned result that this function promises to return.
    if values.len() <= 1 {
        return values.to_vec();
    }

    let middle = values.len() / 2;
    let left = merge_sort(&values[..middle]);
    let right = merge_sort(&values[middle..]);

    merge(&left, &right)
}

// Both inputs to merge are already sorted. We repeatedly take the smaller
// front item, which keeps the combined output sorted.
fn merge(left: &[i32], right: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(left.len() + right.len());
    let (mut left_index, mut right_index) = (0, 0);

    while left_index < left.len() && right_index < right.len() {
        if left[left_index] <= right[right_index] {
            result.push(left[left_index]);
            left_index += 1;
        } else {
            result.push(right[right_index]);
            right_index += 1;
        }
    }

    // One side may still have values. Append both remaining tails; one of
    // these slices will usually be empty.
    result.extend_from_slice(&left[left_index..]);
    result.extend_from_slice(&right[right_index..]);
    result
}

fn main() {
    let numbers = [8, 3, 5, 3, 9, 1, 4];
    let sorted = merge_sort(&numbers);

    println!("Before: {:?}", numbers);
    println!("After:  {:?}", sorted);
    // Merge sort is O(n log n) in the best, average, and worst cases. This
    // implementation uses O(n) additional storage and keeps duplicate values.
}

#[cfg(test)]
mod tests {
    use super::merge_sort;

    #[test]
    fn sorts_empty_single_and_repeated_values() {
        assert_eq!(merge_sort(&[]), Vec::<i32>::new());
        assert_eq!(merge_sort(&[5]), vec![5]);
        assert_eq!(merge_sort(&[4, 1, 3, 1]), vec![1, 1, 3, 4]);
    }
}
