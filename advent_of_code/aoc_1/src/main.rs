//! In this list the three most common IDs are 76, 57, and 43.
//! Multiplying these numbers together gives you 186276.
//! 1. Read the file into a String
//! 2. Split by lines
//! 3. Trim whitespace
//! 4. Skip blank lines
//! 5. Parse each item into an integer.

use std::fs;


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

fn top_three_sort(ids: &mut [u64]) -> Vec<(u64, usize)> {
    ids.sort_unstable();
    let mut counts: Vec<(u64, usize)> = Vec::new();

    let mut i = 0;
    while i < ids.len() {
        let cur = ids[i];
        let mut run_len = 1;

        while i + run_len < ids.len() && ids[i + run_len] == cur{
            run_len += 1;
        }
        counts.push((cur, run_len));
        i += run_len;
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    counts.into_iter().take(3).collect()
}

fn bottom_three_sort(ids: &mut [u64]) -> Vec<(u64, usize)> {
    ids.sort_unstable();
    let mut counts: Vec<(u64, usize)> = Vec::new();

    let mut i = 0;
    while i < ids.len() {
        let cur = ids[i];
        let mut run_len = 1;

        while i + run_len < ids.len() && ids[i + run_len] == cur {
            run_len += 1;
        }
        counts.push((cur, run_len));
        i += run_len;
    }
    counts.sort_by(|a, b| a.1.cmp(&b.1)); //ascending by count
    counts.into_iter().take(3).collect()
}

fn three_sort(ids: &mut [u64]) -> (Vec<(u64, usize)>, Vec<(u64, usize)>) {
    ids.sort_unstable();
    let counts: Vec<(u64, usize)>  = ids
        .chunk_by(|a, b| a == b)
        .map(|chunk| (chunk[0], chunk.len()))
        .collect();

    let mut by_most_common = counts.clone();
    by_most_common.sort_by(|a, b| b.1.cmp(&a.1));
    let top_three = by_most_common.into_iter().take(3).collect();

    let mut by_least_common = counts;
    by_least_common.sort_by(|a, b| a.1.cmp(&b.1));
    let bottom_three = by_least_common.into_iter().take(3).collect();
    (top_three, bottom_three)
}

fn main() -> Result<(), Box<dyn std::error::Error>>{

    // change from list.txt to mylist.txt for final answer :D
    let mut ids = load_list("src/mylist.txt")?;
    println!("Loaded {} Ids.", ids.len());

    let top = top_three_sort(&mut ids);
    println!("Top 3 (id, count): {:?}", top);
    let bot = bottom_three_sort(&mut ids);
    println!("Bottom 3 (id, count): {:?}", bot);
    if bot.len() == 3 {
        let product: u128 = (bot[0].0 as u128) * (bot[1].0 as u128) * (bot[2].0 as u128);
        println!("Product of bottom 3 id's: {}", product);
    }

    if top.len() == 3 {
        let product: u128 = (top[0].0 as u128) * (top[1].0 as u128) * (top[2].0 as u128);
        println!("Product of top 3 id's: {}", product);
    }
    Ok(())
}
