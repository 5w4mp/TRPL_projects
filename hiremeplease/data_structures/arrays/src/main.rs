use std::collections::HashMap;

fn main() {
    // A Rust array has a fixed length that is part of its type: [element_type; length].
    // This one always contains exactly five i32 values.
    let fixed_array: [i32; 5] = [8, 3, 10, 1, 6];
    println!("Fixed-size array: {fixed_array:?}");
    println!("Number of elements: {}", fixed_array.len());

    // A Vec is a growable array. Interview problems often say "array" but expect a Vec
    // because the input length can vary. A slice (&[i32]) lets a function borrow either
    // a Vec or an array without taking ownership of it.
    let mut numbers = vec![8, 3, 10, 1, 6];
    println!("First element: {}", numbers[0]); // Indexing panics if the index is out of bounds.
    println!("Safely get index 99: {:?}", numbers.get(99)); // get() returns None instead.
    println!("Elements at indexes 1 and 2: {:?}", &numbers[1..3]); // The end index is excluded.

    // Read every element by borrowing it. The original Vec remains usable afterwards.
    for number in &numbers {
        print!("{number} ");
    }
    println!();

    // Mutate every element through mutable references; no separate index is needed.
    for number in &mut numbers {
        *number += 1; // * follows the reference to update the value it points to.
    }
    println!("After adding one to each value: {numbers:?}");

    // Common Vec operations: push appends, pop removes the last item, and sort orders items.
    numbers.push(12);
    let removed = numbers.pop();
    numbers.sort();
    println!("Sorted values after push/pop (removed {removed:?}): {numbers:?}");

    let sample = [4, -1, 7, 2, 7];
    println!("Sum: {}", sum(&sample));
    println!("Largest value: {:?}", largest(&sample));
    println!("Two-sum indexes for target 6: {:?}", two_sum(&sample, 6));
    println!("Maximum contiguous-subarray sum: {:?}", max_subarray_sum(&sample));
    println!("Prefix sums: {:?}", prefix_sums(&sample));

    let mut rotated = vec![1, 2, 3, 4, 5];
    rotate_right(&mut rotated, 2);
    println!("Rotated right by two: {rotated:?}");

    // Binary search only works when the values are already sorted.
    let sorted = [1, 3, 5, 7, 9];
    println!("Index of 7 in sorted input: {:?}", binary_search(&sorted, 7));

    // The duplicate-removal function expects sorted input and modifies the Vec in place.
    let mut repeated = vec![1, 1, 2, 2, 2, 4];
    let unique_count = remove_duplicates_sorted(&mut repeated);
    println!("Unique values: {repeated:?}; count: {unique_count}");
}

// Borrow a read-only slice so this works with both arrays and Vecs.
// A slice is a view into existing data; it does not copy or own the elements.
fn sum(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for number in numbers {
        total += number;
    }
    total
}

// Option means the answer may be absent. An empty input has no largest element,
// so returning None is safer than inventing a value or indexing element zero.
fn largest(numbers: &[i32]) -> Option<i32> {
    numbers.iter().copied().max()
}

// Return the indexes of two distinct values that add to target, if such a pair exists.
// HashMap lookup is typically O(1), so the whole pass is typically O(n) time.
// This shouldn't be here, this is a hash map problem.
fn two_sum(numbers: &[i32], target: i32) -> Option<(usize, usize)> {
    // Map each value already seen to its index, so we can find the needed partner quickly.
    let mut earlier_indexes = HashMap::new();

    for (index, &value) in numbers.iter().enumerate() {
        // checked_sub avoids integer overflow for extreme i32 inputs.
        if let Some(needed) = target.checked_sub(value) {
            if let Some(&earlier_index) = earlier_indexes.get(&needed) {
                return Some((earlier_index, index));
            }
        }
        // Insert after checking so one element cannot be paired with itself.
        earlier_indexes.insert(value, index);
    }

    None
}

// Reverse a slice in place using two indexes that move toward the middle.
fn reverse_in_place(numbers: &mut [i32]) {
    let mut left = 0;
    let mut right = numbers.len(); // This is one past the last valid index.

    while left < right {
        right -= 1; // Move to the last not-yet-processed element.
        if left >= right {
            break; // The indexes met (or crossed), so there is nothing left to swap.
        }
        numbers.swap(left, right);
        left += 1;
    }
}

// Rotate right in place. For example, [1, 2, 3, 4, 5] rotated by 2 becomes
// [4, 5, 1, 2, 3]. Three reversals achieve this without allocating another Vec.
fn rotate_right(numbers: &mut [i32], steps: usize) {
    let length = numbers.len();
    if length == 0 {
        return; // Avoid taking a remainder by zero for an empty slice.
    }

    let steps = steps % length; // Rotating by the length (or a multiple) changes nothing.
    numbers.reverse(); // Reverse the entire slice using Rust's standard library.
    numbers[..steps].reverse(); // Reverse the first part.
    numbers[steps..].reverse(); // Reverse the remaining part.
}

// Return a vector where each position contains the sum of all values up to that position.
// Example: [2, 4, 1] becomes [2, 6, 7]. Prefix sums are useful for range-sum problems.
fn prefix_sums(numbers: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(numbers.len());
    let mut running_total = 0;

    for &number in numbers {
        running_total += number;
        result.push(running_total);
    }

    result
}

// Kadane's algorithm: find the largest sum among all contiguous, non-empty subarrays.
// Return None for empty input because it has no non-empty subarray.
fn max_subarray_sum(numbers: &[i32]) -> Option<i32> {
    let (&first, remaining) = numbers.split_first()?;
    let mut best_ending_here = first;
    let mut best_overall = first;

    for &number in remaining {
        // Either extend the current range or start a new one at this number.
        best_ending_here = number.max(best_ending_here + number);
        best_overall = best_overall.max(best_ending_here);
    }

    Some(best_overall)
}

// Find a target in a sorted slice. The returned index is None when it is not present.
// Each step discards half of the remaining search area, giving O(log n) time.
fn binary_search(sorted: &[i32], target: i32) -> Option<usize> {
    let mut low = 0;
    let mut high = sorted.len(); // Search the half-open range low..high.

    while low < high {
        let middle = low + (high - low) / 2; // Avoid low + high potentially overflowing.
        if sorted[middle] == target {
            return Some(middle);
        } else if sorted[middle] < target {
            low = middle + 1; // The target, if present, must be to the right.
        } else {
            high = middle; // The target, if present, must be to the left.
        }
    }

    None
}

// Remove duplicates from a sorted Vec, keeping one copy of each value.
// This edits the existing allocation and returns the new length.
fn remove_duplicates_sorted(numbers: &mut Vec<i32>) -> usize {
    if numbers.is_empty() {
        return 0;
    }

    let mut write_index = 1; // The first value is always unique within the processed part.
    for read_index in 1..numbers.len() {
        if numbers[read_index] != numbers[write_index - 1] {
            numbers[write_index] = numbers[read_index];
            write_index += 1;
        }
    }

    numbers.truncate(write_index); // Discard the leftover duplicate values at the end.
    write_index
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_empty_inputs() {
        assert_eq!(largest(&[]), None);
        assert_eq!(two_sum(&[], 0), None);
        assert_eq!(max_subarray_sum(&[]), None);
        assert_eq!(binary_search(&[], 1), None);
    }

    #[test]
    fn finds_two_sum_indexes() {
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
        assert_eq!(two_sum(&[1, 2], 9), None);
    }

    #[test]
    fn reverses_and_rotates() {
        let mut values = [1, 2, 3, 4, 5];
        reverse_in_place(&mut values);
        assert_eq!(values, [5, 4, 3, 2, 1]);
        rotate_right(&mut values, 2);
        assert_eq!(values, [2, 1, 5, 4, 3]);
    }

    #[test]
    fn searches_and_removes_duplicates() {
        assert_eq!(binary_search(&[1, 3, 5, 7], 5), Some(2));
        assert_eq!(binary_search(&[1, 3, 5, 7], 4), None);

        let mut values = vec![1, 1, 2, 2, 3];
        assert_eq!(remove_duplicates_sorted(&mut values), 3);
        assert_eq!(values, [1, 2, 3]);
    }

    #[test]
    fn computes_array_patterns() {
        assert_eq!(sum(&[2, -1, 4]), 5);
        assert_eq!(largest(&[2, -1, 4]), Some(4));
        assert_eq!(prefix_sums(&[2, -1, 4]), vec![2, 1, 5]);
        assert_eq!(max_subarray_sum(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), Some(6));
    }
}
