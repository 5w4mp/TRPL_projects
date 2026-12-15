// Quick sort sorts a mutable slice in place by choosing a pivot, moving all
// smaller values before it, and then sorting the two resulting sides.
// This implementation uses the last element as the pivot (Lomuto partition).
fn quick_sort(values: &mut [i32]) {
    // Slices of length zero or one are already sorted.
    if values.len() <= 1 {
        return;
    }

    let pivot_index = partition(values);

    // `split_at_mut` safely creates two non-overlapping mutable slices. The
    // pivot itself is skipped because partition already put it in final place.
    let (left, pivot_and_right) = values.split_at_mut(pivot_index);
    let (_, right) = pivot_and_right.split_at_mut(1);
    quick_sort(left);
    quick_sort(right);
}

// Rearrange the slice and return the final position of its pivot.
fn partition(values: &mut [i32]) -> usize {
    let last = values.len() - 1;
    let pivot = values[last];
    let mut smaller_end = 0;

    // At each step, the range before smaller_end contains values <= pivot.
    for current in 0..last {
        if values[current] <= pivot {
            values.swap(smaller_end, current);
            smaller_end += 1;
        }
    }

    // Put the pivot directly after all values that are <= it.
    values.swap(smaller_end, last);
    smaller_end
}

fn main() {
    let mut numbers = vec![10, 7, 8, 9, 1, 5, 5];
    println!("Before: {:?}", numbers);

    quick_sort(&mut numbers);

    println!("After:  {:?}", numbers);
    // `&mut numbers` is a mutable borrow: the function can change the Vec,
    // and Rust ensures we do not use another conflicting borrow at the same time.
    // Quick sort is usually O(n log n), but this pivot strategy can be O(n^2)
    // for already sorted or otherwise unlucky input. Recursion uses stack space.
}

#[cfg(test)]
mod tests {
    use super::quick_sort;

    #[test]
    fn sorts_edge_cases_and_duplicates() {
        let mut empty: Vec<i32> = vec![];
        quick_sort(&mut empty);
        assert_eq!(empty, vec![]);

        let mut values = vec![3, 1, 3, -2, 8, 1];
        quick_sort(&mut values);
        assert_eq!(values, vec![-2, 1, 1, 3, 3, 8]);
    }
}
