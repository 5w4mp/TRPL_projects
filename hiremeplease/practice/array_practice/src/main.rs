mod practice_here;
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
// list . iter creates a Iter over the borrowed slice yielding &i32 references from 0 to list.len() -1
// copied wraps the iterator in a copied adapter, dereferencing the &i32 into plain i32.  Copy trait.
// .max consumes the entire iterator, comparing elements and tracking the largest i32.
// Both functions have O(n) time and O(1) auxillary space.  Largest delegates the loop to
// Rusts iterator adapters, while largest_number executes the traversal explicitly.
fn largest_number(array: &[i32]) -> Option<i32> {
    // Pattern match the first element and the rest of the slice.
    // returns None if array is empty.
    // split_first() safely separates the first element of a slice from everything after it without
    // copying any data. checks that the array is non-empty
    // &first dereferences and copies the i32 at index - into first(i32) while remaining binds to
    // the subslice &array[1..](&[i32])
    let (&first, remaining) = array.split_first()?;

    let mut largest = first; // accumulator variable
    for &element in remaining { // iterates over the subslice remaining
        if element > largest {
            largest = element
        }
    }
    Some(largest)
}


// Make a function that will
// Reverse a slice in place using two indexes that move towards the middle.
fn reverse_in_place(array: &mut [i32]) {
    if array.is_empty(){
        return;
    }
    let mut left = 0;
    let mut right = array.len() - 1;
    while left < right {
        let temp = array[right];
        array[left] = array[right];
        array[right] = temp;
        left += 1;
        right -= 1;
    }
}

// Make a function that will rotate right in place.
// for instance, [1, 2, 3, 4, 5] rotated by 2 becomes
//               [4, 5, 1, 2, 3]
// You will need three reversals to achieve this without allocating another vec.
//
fn rotate_right(list: &mut [i32], steps: usize) {
    let length = list.len();
    if length == 0 {
        return;  // avoid taking a remainder by 0 for an empty slice
    }

    let steps = steps % length;  // Rotating by the length changes nothing.
    reverse_in_place(list);            // Reverse the entire slice using rust's standard library.
    // list is now [5 4 | 3 2 1]
    reverse_in_place(&mut list[..steps]);     // Reverse the first part
    // list is now [4 5 | 3 2 1]
    reverse_in_place(&mut list[steps..]);        // Reverse the remaining part
    // list is now [4 5 | 1 2 3]
}
// This is O(n) time complexity, and O(1) space complexity.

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