use std::collections::HashMap;

use itertools::Itertools;

pub fn total_score(word: String, chars: String, limits: Vec<i32>) -> i32 {
    let word_map: HashMap<char, i32> = word
        .chars()
        .counts()
        .into_iter()
        .map(|(ch, count)| (ch, count as i32))
        .collect();
    chars
        .chars()
        .zip(limits)
        .filter_map(|(ch, limit)| word_map.get(&ch).map(|&count| count.min(limit)))
        .sum()
}

fn main() {
    println!(
        "{}",
        total_score("aabbc".to_string(), "abc".to_string(), vec![2, 1, 3])
    ); // 4
    println!(
        "{}",
        total_score("aba".to_string(), "abc".to_string(), vec![1, 2, 5])
    ); // 2
    println!(
        "{}",
        total_score("leetcode".to_string(), "etc".to_string(), vec![2, 1, 2])
    ); // 4
}
