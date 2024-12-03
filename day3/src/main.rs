use std::fs;
use regex::Regex;

fn main() {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input = input_str.lines();

    let reg = Regex::new(r"mul\(([0-9]+),([0-9]+)\)").unwrap();
    let mut sum: i32 = 0;

    for line in input {
        for (_, [n1, n2]) in reg.captures_iter(line).map(|c| c.extract()) {
            sum += n1.parse::<i32>().expect("Should be valid int") * n2.parse::<i32>().expect("should be valid int");
        }
    }
    println!("Sum: {}", sum);
}
