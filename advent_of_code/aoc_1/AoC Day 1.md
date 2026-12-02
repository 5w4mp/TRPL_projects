Author: 5w4mp  
Date: December 1, 2026  

* Today's task is to identify the three most common IDs in a given list.
* To verify that you have the most common id's, 
* E.g., the three id's given (76, 57, 43) should multiply to equal 186276. 
* The given list to solve the problem is larger, but this list is perfect for a test case.

## Tackling the problem:
* I decided to take the inputs and copy them into a .txt file.  
* The original test case was called list.txt
* The test case to solve the problem is called mylist.txt
* We need to:
	 1. Read the list from a file
	 2. Split the file by lines
	 3. Trim whitespace
	 4. Skip Blank lines
	 5. Parse each str item into an integer
* This means we need a function to load our list and parse it with the above steps.
* We also need a sorting function to find the top 3 id's.
* The multiplication verification can be handled in main.

## The Code: load_list
* load_list
```rust
fn load_list(path: &str) -> Result<Vec<u64>, Box<dyn std::error::Error>> {
	let content = fs::read_to_string(path)?;
	let mut ids = Vec::new();
	
	for (line_num, line) in content.lines().enumerate() {
		let trimmed = line.trim();
		if trimmed.is_empty() {
			continue;
		}
		let id: u64 = trimmed
			.parse()
			.map_err(|e| format!("Line {} ('{}'): {}", line_num + 1, line, e))?;
			ids.push(id);
	} 
	Ok(ids)
}
```
* This function takes in a string slice called path.  It returns a u64 Vector, or an Error.
* We start by reading the list we saved with read_to_string(path)?;
	* The ? Will handle an error for us if one occurs.  
* We make a mutable variable called ids that is an empty vector initially.
* content.lines() returns an iterator over string slices (&str) representing each line in content.  
	* Rather than copying every line into a new String, it yields slices pointing into content and splits on \n or \r\n.
* enumerate() Wraps the lines() iterator and pairs each item with a zero based index, yielding (usize, &str) tuples.
	* This is why the loop unpacks (line_num, line) and adds 1 when reporting 1 based line number error messages.
* trimmed = line.trim()returns a &str slice with leading and trailing whitespace removed, plus it doesn't mutate content!  How nice.
* if trimmed.is_empty(): Checks for characters remaining after trimming.  
	* If the line was blank or whitespace-only, continue skips to the next iteration instead of failing when parsing an integer.
	* 
* `let id = trimmed.parse() calls str::parse::<u64> which reads the ASCII digits in trimmed, and converts them into 64 bit unsigned int`.
* map_err  only activates if parse returns Err(e), and transforms that error message into a String message.
* We then append the u64 value onto the end of the ids vector with ids.push(id).

## The Code: top_three_sort
* Both of these functions follow a 4 step process:
	 1. Sort ids in place so matching numbers sit right next to each other.
	 2. Group consecutive identical IDs into (id, count) tuples.
	 3. Sort those tuples from highest count to lowest count
	 4. Keep only the first 3 tuples and return them as Vec<(u64, usize)>
* The difference is step 2, in how each function scans the sorted list and counts each contiguous group.

```rust
fn top_three_sort(ids: &mut [u64]) -> Vec<(u64, usize)> {
	ids.sort_unstable();
	let mut counts: <Vec(u64, usize)> = Vec::new();
	let mut i = 0;
	
	while i < ids.len() {
		let cur = ids[i];
		let mut run_len = 1;
		
		while i + run_len < ids.len() && ids[i + run_len] == cur {
			run_len += 1;
		}
		counts.push(cur, run_len);
		i += run_len;
	}
	counts.sort_by(|a, b| b.1cmp(&a.1));
	counts.into_iter().take(3).collect()
}
```
* Uses explicit index variables (i and run_len) to walk across the slice manually
* This way isn't very "Rusty" so I'll be using the bottom for my program.

```rust
fn top_three_sorted_idiomatic(ids: &mut [u64]) -> Vec<(u64, usize)> {
	ids.sort_unstable();
	
	let mut counts: Vec<(u64, usize)> = ids
		.chunk_by(|a, b| a == b)
		.map(|chunk| (chunk[0], chunk.len())
		.collect();
	counts.sort_by(|a, b| b.1.cmp(&a.1));
	counts.into_iter().take(3).collect()
}
```
* The first thing we do is take our ids and use sort_unstable to sort them in Ascending order.
* We then make a variable called counts and use some lazy adapters on it.  
* chunk by will take each string slice and separate them wherever the numbers are not equal.  We will then take each one of those chunks and create a tuple with map that contains the id, and how long the chunk is ( how many times it repeats).
* Collect is an eager consumer, and will loop through and consume our adapters (chunk_by, map) until they return none.
* counts.sort_by will sort our counts tuple in descending order,
* counts.into_iter().take(3).collect will put counts into another iterator, take the top 3, and then collect them into a new Vec<(u64, usize)>
