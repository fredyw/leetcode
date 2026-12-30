// https://leetcode.com/problems/maximum-reachable-level/description/
pub fn max_level(x: i32, fast_rate: i32, slow_rate: i32, t: i32) -> i32 {
    let mut time = x;
    let mut t = t;
    while t > 0 && time < 100 {
        if time < 70 {
            if t - fast_rate < 0 {
                break;
            }
            t -= fast_rate;
        } else {
            if t - slow_rate < 0 {
                break;
            }
            t -= slow_rate;
        }
        time += 1;
    }
    time
}

fn main() {
    println!("{}", max_level(68, 2, 5, 9)); // 71
    println!("{}", max_level(70, 2, 5, 12)); // 72
    println!("{}", max_level(90, 87, 88, 970)); // 100
}
