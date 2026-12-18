// Sum Function
fn sum(array: &[i32]) -> Option<i32> {
    let mut total = 0;
    for &item in array{
        total += item;
    }
    Some(total)
}
// Largest Function
fn largest(array: &[i32]) -> Option<i32> {
    let (&first, remaining) = array.split_first()?;
    let mut largest = first;
    for &item in remaining {
        if item > largest {
            largest = item;
        }
    }
    Some(largest)
}
// Reverse In place
fn reverse_array(array: &mut [i32]) {
    if array.is_empty(){
        return;
    }
    let mut left = 0;
    let mut right = array.len() - 1;
    while left < right {
        let temp = array[left];
        array[left] = array[right];
        array[right] = temp;
        left += 1;
        right -= 1;
    }
}
// Right Rotate
fn right_rotate(array: &mut [i32], steps: usize) {
    let length = array.len();
    if length == 0 {
        return;
    }
    let steps = steps % length;
    reverse_array(array);
    reverse_array(&mut array[..steps]);
    reverse_array(&mut array[steps..]);
}
// Left Rotate
fn left_rotate(array: &mut [i32], steps: usize) {
    let length = array.len();
    if length == 0 {
        return;
    }
    let steps = steps % length;
    reverse_array(&mut array[steps..]);
    reverse_array(&mut array[..steps]);
    reverse_array(array);
}
// Prefix Sum
fn prefix_sum(array: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(array.len());
    let mut running_total = 0;
    for &item in array {
        running_total += item;
        result.push(running_total);
    }
    result
}
// Kadane's Algorithm
fn kadane(array: &[i32]) -> Option<i32> {
    let (&first, remaining) = array.split_first()?;
    let mut cur_best = first;
    let mut best_overall = first;
    for &item in remaining {
        cur_best = item.max(cur_best + item);
        best_overall = best_overall.max(cur_best);
    }
    Some(best_overall)
}
// Remove Duplicates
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
#[cfg(test)]
mod tests {
    use super::*;

    // --- sum ---
    #[test]
    fn test_sum() {
        assert_eq!(sum(&[]), Some(0));               // 0 elements
        assert_eq!(sum(&[42]), Some(42));            // 1 element
        assert_eq!(sum(&[-5, 2, -3, 10]), Some(4));  // mixed negatives
    }

    // --- largest ---
    #[test]
    fn test_largest() {
        assert_eq!(largest(&[]), None);                 // empty
        assert_eq!(largest(&[7]), Some(7));             // single
        assert_eq!(largest(&[-10, -3, -25]), Some(-3)); // all negative!
        assert_eq!(largest(&[1, 9, 3, 9]), Some(9));    // duplicates
    }

    // --- reverse_array ---
    #[test]
    fn test_reverse_array() {
        let mut empty: [i32; 0] = [];
        reverse_array(&mut empty);
        assert_eq!(empty, []);

        let mut single = [5];
        reverse_array(&mut single);
        assert_eq!(single, [5]);

        let mut even = [1, 2, 3, 4];
        reverse_array(&mut even);
        assert_eq!(even, [4, 3, 2, 1]);

        let mut odd = [1, 2, 3, 4, 5];
        reverse_array(&mut odd);
        assert_eq!(odd, [5, 4, 3, 2, 1]);
    }

    // --- right_rotate ---
    #[test]
    fn test_right_rotate() {
        let mut empty: [i32; 0] = [];
        right_rotate(&mut empty, 3);
        assert_eq!(empty, []);

        let mut arr = [1, 2, 3, 4, 5];
        right_rotate(&mut arr, 2);
        assert_eq!(arr, [4, 5, 1, 2, 3]);

        // Rotate by steps > length (7 % 5 == 2)
        let mut wrap = [1, 2, 3, 4, 5];
        right_rotate(&mut wrap, 7);
        assert_eq!(wrap, [4, 5, 1, 2, 3]);

        // Rotate by 0 or exact length (no change)
        let mut same = [1, 2, 3];
        right_rotate(&mut same, 3);
        assert_eq!(same, [1, 2, 3]);
    }

    // --- left_rotate ---
    #[test]
    fn test_left_rotate() {
        let mut arr = [1, 2, 3, 4, 5];
        left_rotate(&mut arr, 2);
        assert_eq!(arr, [3, 4, 5, 1, 2]);

        let mut wrap = [1, 2, 3, 4, 5];
        left_rotate(&mut wrap, 7);
        assert_eq!(wrap, [3, 4, 5, 1, 2]);
    }

    // --- prefix_sum ---
    #[test]
    fn test_prefix_sum() {
        assert_eq!(prefix_sum(&[]), vec![]);
        assert_eq!(prefix_sum(&[5]), vec![5]);
        assert_eq!(prefix_sum(&[2, 4, 1]), vec![2, 6, 7]);
        assert_eq!(prefix_sum(&[3, -1, 4]), vec![3, 2, 6]);
    }

    // --- kadane ---
    #[test]
    fn test_kadane() {
        assert_eq!(kadane(&[]), None);                              // empty
        assert_eq!(kadane(&[-4]), Some(-4));                        // single negative
        assert_eq!(kadane(&[-5, -2, -8]), Some(-2));                // all negative
        assert_eq!(kadane(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), Some(6)); // classic case
    }

    // --- remove_duplicates ---
    #[test]
    fn test_remove_duplicates() {
        // Empty
        let mut empty = vec![];
        assert_eq!(remove_duplicates(&mut empty), 0);
        assert_eq!(empty, vec![]);

        // Single element
        let mut single = vec![10];
        assert_eq!(remove_duplicates(&mut single), 1);
        assert_eq!(single, vec![10]);

        // Normal with duplicates
        let mut nums = vec![1, 1, 2, 2, 3, 3, 3];
        let new_len = remove_duplicates(&mut nums);
        assert_eq!(new_len, 3);
        assert_eq!(nums, vec![1, 2, 3]);

        // All identical
        let mut all_same = vec![7, 7, 7];
        assert_eq!(remove_duplicates(&mut all_same), 1);
        assert_eq!(all_same, vec![7]);
    }
}
