// Dynamic programming (DP) solves a problem by reusing answers to smaller
// overlapping problems, rather than recalculating the same answers repeatedly.
// This file shows two common styles for the Fibonacci sequence.
//
// Fibonacci starts 0, 1, and each next number is the sum of the previous two.
// The functions return Option<u64> because sufficiently large results do not
// fit in u64; checked arithmetic lets us report that safely instead of wrapping.

// Top-down DP (memoization): solve the requested value recursively and save
// each answer in `memo` so future calls can reuse it.
fn fibonacci_memoized(n: usize) -> Option<u64> {
    fn calculate(n: usize, memo: &mut [Option<u64>]) -> Option<u64> {
        if let Some(answer) = memo[n] {
            return Some(answer);
        }

        let answer = calculate(n - 1, memo)?.checked_add(calculate(n - 2, memo)?)?;
        memo[n] = Some(answer);
        Some(answer)
    }

    let mut memo = vec![None; n.saturating_add(1)];
    memo[0] = Some(0);
    if n >= 1 {
        memo[1] = Some(1);
    }
    calculate(n, &mut memo)
}

// Bottom-up DP (tabulation): start from the smallest known answers and build
// forward. Only the previous two values are needed, so this uses O(1) memory.
fn fibonacci_iterative(n: usize) -> Option<u64> {
    if n == 0 {
        return Some(0);
    }

    let (mut previous, mut current) = (0_u64, 1_u64);
    for _ in 1..n {
        let next = previous.checked_add(current)?;
        previous = current;
        current = next;
    }
    Some(current)
}

fn main() {
    let n = 10;
    println!("Fibonacci({n}) memoized: {:?}", fibonacci_memoized(n));
    println!("Fibonacci({n}) iterative: {:?}", fibonacci_iterative(n));
    println!("Fibonacci(100) iterative: {:?}", fibonacci_iterative(100));

    // Both approaches take O(n) time. Memoization uses O(n) stored results
    // and recursive call-stack space; the iterative form uses O(1) extra space.
    // DP is useful when subproblems overlap, such as Fibonacci or many
    // optimization problems. It is not automatically the best tool for all tasks.
}

#[cfg(test)]
mod tests {
    use super::{fibonacci_iterative, fibonacci_memoized};

    #[test]
    fn both_approaches_agree_on_small_values_and_report_overflow() {
        for n in 0..=20 {
            assert_eq!(fibonacci_memoized(n), fibonacci_iterative(n));
        }
        assert_eq!(fibonacci_iterative(0), Some(0));
        assert_eq!(fibonacci_iterative(10), Some(55));
        assert_eq!(fibonacci_iterative(100), None);
    }
}
