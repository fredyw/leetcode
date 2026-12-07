// https://leetcode.com/problems/k-step-array-simulation/description/
pub fn simulate_array(mut nums: Vec<i32>, k: i32) -> Vec<i32> {
    for _ in 0..k {
        let mut tmp = nums.clone();
        for i in 0..nums.len() {
            let mut num = nums[i];
            if i > 0 && nums[i] > nums[i - 1] {
                num += 1;
            }
            if i + 1 < nums.len() && nums[i] <= nums[i + 1] {
                num -= 1;
            }
            tmp[i] = num;
        }
        nums = tmp;
    }
    nums
}

fn main() {
    println!("{:?}", simulate_array(vec![3, 1, 2, 4, 2], 1)); // [3,0,2,5,2]
    println!("{:?}", simulate_array(vec![1, 1, 2, 2], 2)); // [-1,-1,2,2]
}
