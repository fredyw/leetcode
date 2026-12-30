// https://leetcode.com/problems/simulate-bomb-explosions-and-falling-boxes/description/
pub fn final_grid(grid: Vec<Vec<char>>) -> Vec<Vec<char>> {
    todo!()
}

fn main() {
    println!(
        "{:?}",
        final_grid(vec![
            vec!['#', '#', '#'],
            vec!['-', '-', '*'],
            vec!['-', '-', '-']
        ])
    ); // [['-', '-', '-'], ['-', '-', '*'], ['#', '-', '-']]
    println!("{:?}", final_grid(vec![vec!['-', '*'], vec!['#', '-']])); // [['-', '*'], ['#', '-']]
    println!(
        "{:?}",
        final_grid(vec![vec!['-', '*', '#'], vec!['#', '-', '-']])
    ); // [['-', '*', '-'], ['-', '-', '-']]
    println!(
        "{:?}",
        final_grid(vec![vec!['#', '*', '-', '#'], vec!['-', '-', '*', '-']])
    ); // [['-', '*', '-', '-'], ['-', '-', '*', '-']]
}
