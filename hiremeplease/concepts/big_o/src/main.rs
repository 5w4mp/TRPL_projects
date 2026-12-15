// Big O describes how an algorithm's work grows as its input gets larger.
// It does not tell us an exact run time; it helps compare growth rates.

// O(1): the number of operations stays about the same as the input grows.
fn first_item(values: &[i32]) -> Option<i32> {
    values.first().copied()
}

// O(n): in the worst case, we inspect every item once.
fn contains(values: &[i32], target: i32) -> bool {
    for &value in values {
        if value == target {
            return true;
        }
    }
    false
}

// O(n^2): for each item, this example compares it with every later item.
// It returns all pairs of positions whose values are equal.
fn duplicate_pairs(values: &[i32]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();

    for left in 0..values.len() {
        for right in (left + 1)..values.len() {
            if values[left] == values[right] {
                pairs.push((left, right));
            }
        }
    }

    pairs
}

// O(log n): binary search halves the remaining range each time. The input
// must already be sorted for this shrinking-range logic to be correct.
fn binary_search(sorted: &[i32], target: i32) -> Option<usize> {
    let (mut low, mut high) = (0, sorted.len());

    while low < high {
        let middle = low + (high - low) / 2;
        match sorted[middle].cmp(&target) {
            std::cmp::Ordering::Equal => return Some(middle),
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
        }
    }

    None
}

fn main() {
    let items = [4, 7, 4, 2, 9];

    println!("O(1) first item: {:?}", first_item(&items));
    println!("O(n) contains 9: {}", contains(&items, 9));
    println!("O(n^2) duplicate pairs: {:?}", duplicate_pairs(&items));
    println!("O(log n) search in sorted data: {:?}", binary_search(&[1, 3, 5, 7, 9], 7));

    // Space complexity describes extra memory use too. For example,
    // duplicate_pairs uses O(k) output space, where k is the number of pairs.
    // Big O usually ignores constant factors: O(2n) is written as O(n).
}

#[cfg(test)]
mod tests {
    use super::{binary_search, contains, duplicate_pairs, first_item};

    #[test]
    fn examples_work_for_empty_and_non_empty_inputs() {
        assert_eq!(first_item(&[]), None);
        assert_eq!(first_item(&[8, 2]), Some(8));
        assert!(contains(&[1, 2, 3], 2));
        assert!(!contains(&[1, 2, 3], 9));
        assert_eq!(duplicate_pairs(&[5, 5, 1, 5]), vec![(0, 1), (0, 3), (1, 3)]);
        assert_eq!(binary_search(&[1, 3, 5], 3), Some(1));
    }
}
