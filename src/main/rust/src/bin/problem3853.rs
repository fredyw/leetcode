// https://leetcode.com/problems/merge-close-characters/description/
pub fn merge_characters(s: String, k: i32) -> String {
    let k = k.max(0) as usize;
    let mut last = [None::<usize>; 26];
    let mut answer = String::with_capacity(s.len());
    for b in s.bytes() {
        let idx = (b - b'a') as usize;
        if let Some(prev) = last[idx]
            && answer.len() - prev <= k
        {
            continue;
        }
        last[idx] = Some(answer.len());
        answer.push(b as char);
    }
    answer
}

fn main() {
    println!("{}", merge_characters("abca".to_string(), 3)); // "abc"
    println!("{}", merge_characters("aabca".to_string(), 2)); // "abca"
    println!("{}", merge_characters("yybyzybz".to_string(), 2)); // "ybzybz"
}
