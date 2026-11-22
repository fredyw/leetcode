// https://leetcode.com/problems/count-dominant-elements/description/
pub fn count_dominant_elements(nums: Vec<i32>) -> i32 {
    if nums.len() == 1 {
        return 1;
    }
    let mut answer = 0;
    for i in 0..nums.len() {
        if i == 0 {
            if i + 1 < nums.len() && nums[i + 1] <= nums[i] {
                answer += 1;
            }
        } else if i == nums.len() - 1 {
            if nums[i - 1] <= nums[i] {
                answer += 1;
            }
        } else {
            if (nums[i - 1] as f64 + nums[i + 1] as f64) / 2.0 <= nums[i] as f64 {
                answer += 1;
            }
        }
    }
    answer
}

fn main() {
    println!("{}", count_dominant_elements(vec![1, 10, 2])); // 1
    println!("{}", count_dominant_elements(vec![6, 4, 2])); // 2
    println!("{}", count_dominant_elements(vec![7])); // 1
}
