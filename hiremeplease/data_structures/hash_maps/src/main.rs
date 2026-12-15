use std::collections::HashMap;

fn main() {
    // A HashMap stores pairs: one key and one value. You look up a value by its key,
    // much like looking up a word in a dictionary. Keys must be unique.
    let mut scores: HashMap<&str, i32> = HashMap::new();
    scores.insert("Ada", 98);
    scores.insert("Grace", 100);
    scores.insert("Ada", 99); // Inserting the same key replaces its old value.
    println!("Ada's latest score: {:?}", scores.get("Ada"));
    println!("Unknown student's score: {:?}", scores.get("Linus")); // None means absent.

    // Entry is useful when we want to add a default only if the key is missing.
    *scores.entry("Linus").or_insert(0) += 87;
    println!("All scores: {scores:?}");

    let words = ["rust", "is", "fun", "rust", "is", "fast"];
    println!("Word counts: {:?}", word_frequencies(&words));
    println!("Two-sum indexes: {:?}", two_sum(&[2, 7, 11, 15], 9));
    println!("First unique character: {:?}", first_unique_char("swiss"));
    println!(
        "Anagram groups: {:?}",
        group_anagrams(&["eat", "tea", "tan", "ate", "nat", "bat"])
    );
}

// Count how many times each word appears. The key is the word and the value is its count.
// This is typically O(n) time because HashMap insertion and lookup are typically O(1).
fn word_frequencies(words: &[&str]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    for &word in words {
        // entry(word) finds the existing count or creates a new count starting at zero.
        // We own a String here because the returned map must be able to own its keys.
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }

    counts
}

// Return indexes of two different numbers that add up to target.
// We remember earlier numbers so we can find the matching partner in one pass.
fn two_sum(numbers: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut seen = HashMap::new(); // number -> index where we saw that number

    for (index, &number) in numbers.iter().enumerate() {
        // If number + partner = target, then partner = target - number.
        // checked_sub handles extreme integer values without overflowing.
        if let Some(partner) = target.checked_sub(number) {
            if let Some(&partner_index) = seen.get(&partner) {
                return Some((partner_index, index));
            }
        }

        // Add this number after checking, so we never match an element with itself.
        seen.insert(number, index);
    }

    None // No pair was found.
}

// Return the byte index of the first character that occurs exactly once.
// HashMap counts are convenient; char_indices keeps indexes valid for UTF-8 strings.
fn first_unique_char(text: &str) -> Option<usize> {
    let mut counts = HashMap::new();

    for character in text.chars() {
        *counts.entry(character).or_insert(0usize) += 1;
    }

    // Walk the original text again so the first unique character stays the answer.
    text.char_indices()
        .find(|&(_, character)| counts.get(&character) == Some(&1))
        .map(|(byte_index, _)| byte_index)
}

// Words are anagrams when rearranging their letters makes the same word.
// Sorting each word's letters creates a shared key for all of its anagrams.
fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();

    for &word in words {
        let mut letters: Vec<char> = word.chars().collect();
        letters.sort_unstable();
        let key: String = letters.into_iter().collect();
        groups.entry(key).or_default().push(word.to_string());
    }

    // HashMap iteration order is intentionally unspecified, so group order may vary.
    groups.into_values().collect()
}

// Return true when both strings contain the same characters with the same counts.
fn are_anagrams(first: &str, second: &str) -> bool {
    if first.chars().count() != second.chars().count() {
        return false;
    }

    let mut counts = HashMap::new();
    for character in first.chars() {
        *counts.entry(character).or_insert(0i32) += 1;
    }
    for character in second.chars() {
        let Some(count) = counts.get_mut(&character) else {
            return false;
        };
        *count -= 1;
        if *count < 0 {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_and_finds_two_sum() {
        assert_eq!(word_frequencies(&["a", "b", "a"]).get("a"), Some(&2));
        assert_eq!(two_sum(&[2, 7, 11], 9), Some((0, 1)));
        assert_eq!(two_sum(&[1, 2, 3], 10), None);
        assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
    }

    #[test]
    fn handles_unique_characters_and_unicode() {
        assert_eq!(first_unique_char("swiss"), Some(1));
        assert_eq!(first_unique_char("aabb"), None);
        assert_eq!(first_unique_char("éaé"), Some("é".len()));
    }

    #[test]
    fn compares_anagrams() {
        assert!(are_anagrams("listen", "silent"));
        assert!(!are_anagrams("hello", "world"));
        assert_eq!(group_anagrams(&["eat", "tea", "bat"]).len(), 2);
    }
}
