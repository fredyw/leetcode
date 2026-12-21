pub fn total_score(word: String, chars: String, limits: Vec<i32>) -> i32 {
    todo!()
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
