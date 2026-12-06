use std::collections::HashSet;

// https://leetcode.com/problems/find-the-mirror-exception/description/
pub fn find_mirror_exception(nums: Vec<i32>) -> i32 {
    let set: HashSet<i32> = nums.iter().map(|&num| num).collect();
    for num in &nums {
        let rev: i32 = num
            .to_string()
            .chars()
            .rev()
            .collect::<String>()
            .parse()
            .unwrap();
        if !set.contains(&rev) {
            return *num;
        }
    }
    -1
}

fn main() {
    println!("{}", find_mirror_exception(vec![19, 18, 18, 18, 91])); // 18
    println!("{}", find_mirror_exception(vec![7])); // -1
}
