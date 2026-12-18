//! Helpful tips for learning:
//! The only two functions that use split_first() are:
//! Kadane's Algorithm: finding the largest sum for a contiguous sub array, non empty.
//! largest: Takes in a reference to an array and returns the largest element
//! Use split_first() when you need a 'seed' form the data itself:
//! 1.) finding a min, max, best streak, or comparing adjacent items where there is no safe
//!     default like 0 or "".
//! 2.) An empty input has no valid answer: the ? cleanly exits without an extra if statement guard.
//! 3.) You don't want to process element 0 inside a loop:  Peeling off the head lets you just loop
//!     naturally over remaining with for &item in remaining instead of juggling indices like
//!     for i in 1..array.len()
//!




// TODO:
// Make a function that takes in a list, and outputs adding each item in the list together.
// Borrow a read-only slice.
fn sum(array: &[i32]) -> Option<i32> {
    let mut total = 0;
    for &item in array {
        total += item;
    }
    Some(total)
}

// TODO:
// Make a function that takes in a reference to an array, and returns the largest element.
// Remember, returning None is safer than inventing a value or indexing element 0.
fn largeset(array: &[i32]) -> Option<i32> {
    let (&first, remaining) = array.split_first()?;
    let mut largest = first;
    for &item in remaining {
        if item > largest {
            largest = item;
        }
    }
    Some(largest)

}


// TODO:
// Make a function that will
// Reverse a slice in place using two indexes that move towards the middle.
fn reverse_in_place(array: &mut [i32]) {
    if array.is_empty() {
        return;
    }
    let mut left = 0;
    let mut right = array.len();
    while left < right {
        let temp = array[left];
        array[left] = array[right];
        array[right] = temp;
        left += 1;
        right -= 1;
    }
}

// TODO:
// Make a function that will rotate right in place.
// for instance, [1, 2, 3, 4, 5] rotated by 2 becomes
//               [4, 5, 1, 2, 3]
// You will need three reversals to achieve this without allocating another vec.
// You will need to use the function above as a helper function to solve this problem.
fn r_rotate(array: &mut [i32], steps: usize) {
    let length = array.len();
    if length == 0 {
        return;
    }
    let steps = steps % length;
    reverse_in_place(array);
    reverse_in_place(&mut array[..steps]);
    reverse_in_place(&mut array[steps..]);
}


// TODO:
// Return a vector where each position contains the sum of all values up to that position.
// [2, 4, 1] becomes [2, 6, 7].  Prefix sums are useful for range-sum problems.
fn prefix_sum(array: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(array.len());
    let mut running_total = 0;
    for &item in array {
        running_total += item;
        result.push(running_total);
    }
    result
}

// TODO:
// Write Kadane's algorithm: Find the largest sum among all contiguous, non empty subarrays.
// Return None for empty input because it has no non-empty subarray.
fn largest_sum(array: &[i32]) -> Option<i32> {
    let (&first, remaining) = array.split_first()?;
    let mut current_best = first;
    let mut best_overall = first;
    for &item in remaining {
        current_best = item.max(current_best + item);
        best_overall = best_overall.max(current_best);
    }
    Some(best_overall)
}

// TODO:
// Write a function to remove duplicates from a sorted Vec, keeping one copy of each value.
// This will edit the existing allocation and returns the new length.

fn remove_duplicates(array: &mut Vec<i32>) -> usize {
    if array.is_empty() {
        return 0;
    }
    let mut write = 0;

    for read in 1..array.len() {
        if array[read] != array[write] {
            write += 1;
            array[write] = array[read];
        }
    }
    let new_len = write + 1;
    array.truncate(new_len);
    new_len

}
