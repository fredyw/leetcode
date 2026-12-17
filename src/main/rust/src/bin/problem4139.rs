// https://leetcode.com/problems/longest-subsequence-with-prime-differences-i/description/
pub fn longest_good_subsequence(nums: Vec<i32>) -> i32 {
    fn get_primes(n: usize) -> Vec<usize> {
        if n < 2 {
            return vec![];
        }
        let mut is_prime = vec![true; n + 1];
        is_prime[0] = false;
        is_prime[1] = false;
        let mut i = 2;
        while i * i <= n {
            if is_prime[i] {
                for j in (i * i..=n).step_by(i) {
                    is_prime[j] = false;
                }
            }
            i += 1;
        }
        (2..=n).filter(|&i| is_prime[i]).collect()
    }

    fn dfs(i: usize, n: usize, primes: &[usize], memo: &mut [i32]) -> i32 {
        if memo[i] != -1 {
            return memo[i];
        }
        let mut best = 1;
        for &p in primes {
            if i + p < n {
                best = best.max(1 + dfs(i + p, n, primes, memo));
            } else {
                break;
            }
        }
        memo[i] = best;
        best
    }

    let n = nums.len();
    let primes = get_primes(n);
    let mut memo = vec![-1; n];
    (0..n)
        .map(|i| dfs(i, n, &primes, &mut memo))
        .max()
        .unwrap_or(0)
}

fn main() {
    println!("{}", longest_good_subsequence(vec![5, 20, 11])); // 2
    println!("{}", longest_good_subsequence(vec![12, 5, 10, 13, 15, 6])); // 3
}
