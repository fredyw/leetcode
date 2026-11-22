// https://leetcode.com/problems/assign-umbrella-on-rainy-days/description/
pub fn assign_umbrella(rain: Vec<i32>) -> Vec<String> {
    let mut answer = Vec::new();
    let mut alice_turn;
    let mut alice_count = 0;
    let mut bob_turn;
    let mut bob_count = 0;
    for i in 0..rain.len() {
        alice_turn = rain[i] == 1 && i + 1 < rain.len() && (rain[i] == rain[i + 1]);
        bob_turn = rain[i] == 1;
        if alice_turn && (alice_count <= bob_count) {
            alice_count += 1;
            alice_turn = true;
            bob_turn = false;
        } else if bob_turn {
            bob_count += 1;
            alice_turn = false;
            bob_turn = true;
        }
        if alice_turn {
            answer.push("Alice".to_string());
        } else if bob_turn {
            answer.push("Bob".to_string());
        } else {
            answer.push("None".to_string());
        }
    }
    answer
}

fn main() {
    println!("{:?}", assign_umbrella(vec![1, 1, 0, 1, 1])); // ["Alice","Bob","None","Alice","Bob"]
    println!("{:?}", assign_umbrella(vec![0, 1, 0, 1])); // ["None","Bob","None","Bob"]
}
