// https://leetcode.com/problems/minimum-range-after-sum-operations/description/
pub fn min_range(a: i32, b: i32, c: i32) -> i32 {
    let mut v = vec![a, b, c];
    v.sort_unstable();
    if v[0] + v[1] < v[2] {
        v[2] = v[0] + v[1];
    }
    v[2] - v[0]
}

fn main() {
    println!("{}", min_range(9, 2, 5)); // 5
    println!("{}", min_range(5, 7, 6)); // 2
    println!("{}", min_range(3, 3, 3)); // 0
}
