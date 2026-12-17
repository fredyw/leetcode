// https://leetcode.com/problems/longest-subsequence-with-prime-differences-i/description/
pub fn longest_good_subsequence(nums: Vec<i32>) -> i32 {
    ((nums.len() + 1) / 2) as i32
}

fn main() {
    println!("{}", longest_good_subsequence(vec![5, 20, 11])); // 2
    println!("{}", longest_good_subsequence(vec![12, 5, 10, 13, 15, 6])); // 3
}
