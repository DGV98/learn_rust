use std::fs;
use std::path::Path;

fn main() {
    let colors: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let file_path = Path::new("sample.txt");
    let contents = fs::read_to_string(file_path).expect("Something went wrong");
    println!("{}", contents);
    let mut curr = 0;
    let mut ans = 0;
    for i in contents.chars() {
        // println!("Curr: {}, ans: {}, i: {}", curr, ans, i);
        let index = colors.iter().position(|&r| r == i).unwrap();
        if i == colors[curr] {
            ans += 6;
        } else {
            if index > curr {
                ans += index - curr;
            } else {
                ans += 6 - (curr - index);
            }
        }
        curr = index;
        // println!("Curr: {}, ans: {}, i: {}", curr, ans, i);
    }
    println!("{ans}")
}
