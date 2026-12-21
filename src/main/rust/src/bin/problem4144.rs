pub fn extremum_ratio_sum(nums: Vec<i32>) -> f64 {
    let mut answer = 0.0;
    for i in 0..nums.len() {
        let mut min = f64::MAX;
        let mut max = f64::MIN;
        for j in i..nums.len() {
            min = min.min(nums[j] as f64);
            max = max.max(nums[j] as f64);
            answer += max / min;
        }
    }
    answer
}

fn main() {
    println!("{}", extremum_ratio_sum(vec![1, 3, 2])); // 10.50000
    println!("{}", extremum_ratio_sum(vec![3, 7])); // 4.33333
    println!("{}", extremum_ratio_sum(vec![6, 6, 6, 6, 6])); // 15.00000
}
