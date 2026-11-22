// https://leetcode.com/problems/count-consistent-subarrays-i/description/
pub fn count_consistent(nums: Vec<i32>) -> i32 {
    let mut answer = 0;
    for i in 0..nums.len() {
        let mut min = nums[i];
        let mut and = nums[i];
        for j in i..nums.len() {
            min = min.min(nums[j]);
            and &= nums[j];
            if min == and {
                answer += 1;
            }
        }
    }
    answer
}

fn main() {
    println!("{}", count_consistent(vec![5, 3, 1, 2])); // 6
    println!("{}", count_consistent(vec![1, 1, 1])); // 6
    println!("{}", count_consistent(vec![0])); // 1
}
