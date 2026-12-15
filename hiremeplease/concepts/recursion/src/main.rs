// Recursion happens when a function calls itself to solve a smaller version
// of the same problem. Every recursive function needs:
// 1. A base case that stops the recursion.
// 2. A recursive step that moves closer to the base case.

// Return n! (n factorial): 5! = 5 * 4 * 3 * 2 * 1. The result is Option
// because factorial grows quickly and can exceed the range of u64.
fn factorial(n: u64) -> Option<u64> {
    // Base case: by definition, 0! is 1. This also stops the recursion.
    if n == 0 {
        return Some(1);
    }

    // Recursive case: n! = n * (n - 1)!. `?` returns None if multiplication
    // overflows, and otherwise unwraps the successful checked result.
    n.checked_mul(factorial(n - 1)?)
}

// Recursively add every number in a slice. The empty slice is the base case.
fn sum_recursive(numbers: &[i32]) -> i32 {
    match numbers.split_first() {
        None => 0,
        // `first` is a reference to the first value; `rest` is the remaining
        // slice. Each call gets a shorter slice, so it eventually becomes empty.
        Some((first, rest)) => *first + sum_recursive(rest),
    }
}

fn main() {
    println!("5! = {:?}", factorial(5));
    println!("21! = {:?} (may exceed u64)", factorial(21));
    println!("Sum = {}", sum_recursive(&[2, 4, 6, 8]));
    println!("Empty sum = {}", sum_recursive(&[]));

    // The recursive sum visits each element once: O(n) time. Its recursive
    // calls use O(n) stack space. For very long inputs, an iterative loop can
    // avoid deep recursion and the possibility of exhausting the call stack.
}

#[cfg(test)]
mod tests {
    use super::{factorial, sum_recursive};

    #[test]
    fn base_cases_and_regular_cases_work() {
        assert_eq!(factorial(0), Some(1));
        assert_eq!(factorial(5), Some(120));
        assert_eq!(factorial(21), None);
        assert_eq!(sum_recursive(&[1, 2, 3]), 6);
        assert_eq!(sum_recursive(&[]), 0);
    }
}
