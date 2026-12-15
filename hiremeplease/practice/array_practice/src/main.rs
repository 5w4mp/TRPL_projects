mod practice_here;

use std::*;
use std::fs::write;
//! This is an array practice
fn main() {
    let mut list = vec![1, 2, 3, 4, 5];

    println!("The first number is: {}", list[0]);
    println!("The last number is: {:?}", list.get(4));
    println!("Out of bounds check: {:?}", list.get(99));
    println!("Elements one and two: {:?}", &list[1..2]);

    // read every Vec by borrowing it, we can still use list after.
    for item in &list {
        print!("{item}")
    }
    println!();

    // Mutate every element through mutable references.  No separate index is needed.
    for item in &mut list {
        *item +=1;
    }
    println!("After adding one to each value: {list:?}");

}

// Make a function that takes in a list, and outputs adding each item in the list together.
// Borrow a read-only slice.
fn sum(list: &[i32]) -> i32 {
    let mut total = 0;
    for item in list {
        total += item;
    }
    total
}

// Make a function that takes in a reference to an array, and returns the largest element.
// Remember, returning None is safer than inventing a value or indexing element 0.
fn largest(list: &[i32]) -> Option<i32> {
    list.iter().copied().max()
}

// Make a function that will
// Reverse a slice in place using two indexes that move towards the middle.
fn reverse_in_place(list: &mut [i32]) {
    let mut left = 0;
    let mut right = list.len(); // This is one past the last valid index.

    while left < right {
        right -= 1; // Move to the lsat not yet processed element
        if left >= right {
            break; // The indexes met, so there is nothing left to swap
        }
        list.swap(left, right);
        left += 1;
    }
}

// Make a function that will rotate right in place.
// for instance, [1, 2, 3, 4, 5] rotated by 2 becomes
//               [4, 5, 1, 2, 3]
// You will need three reversals to achieve this without allocating another vec.
fn rotate_right(list: &mut [i32], steps: usize) {
    let length = list.len();
    if length == 0 {
        return;  // avoid taking a remainder by 0 for an empty slice
    }

    let steps = steps % length;  // Rotating by the length changes nothing.
    list.reverse();            // Reverse the entire slice using rust's standard library.
    list[..steps].reverse();      // Reverse the first part
    list[steps..].reverse();        // Reverse the remaining part
}

// Return a vector where each position contains the sum of all values up to that position.
// [2, 4, 1] becomes [2, 6, 7].  Prefix sums are useful for range-sum problems.
fn prefix_sums(list: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(list.len());
    let mut running_total = 0;

    for &item in list {
        running_total += item;
        result.push(running_total);
    }
    result
}

// Write Kadane's algorithm: Find the largest sum among all contiguous, non empty subarrays.
// Return None for empty input because it has no non-empty subarray.
fn max_subarray_sum(list: &[i32]) -> Option<i32> {
    let (&first, remaining) = list.split_first()?;
    let mut best_ending_here = first;
    let mut best_overall = first;

    for &item in remaining {
        // either extend the current range or start a new one at this number
        best_ending_here = item.max(best_ending_here + item);
        best_overall = best_overall.max(best_ending_here);
    }
    Some(best_overall)
}

// Write a function to remove duplicates from a sorted Vec, keeping one copy of each value.
// This will edit the existing allocation and returns the new length.

fn remove_duplicates_sorted(list: &mut Vec<i32>) -> usize {
    if list.is_empty() {
        return 0;
    }

    let mut write_index = 1; // The first val is always unique within the processed part.
    for read_index in 1..list.len() {
        if list[read_index] != list[write_index - 1] {
            list[write_index] = list[read_index];
            write_index += 1;
        }
    }
    list.truncate(write_index); // Discard the leftover duplicate values at the end
    write_index
}