use std::fs;
use regex::Regex;

fn main() {
    task1();
    task2();
}

fn task1() {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input = input_str.lines();

    let reg = Regex::new(r"mul\(([0-9]+),([0-9]+)\)").unwrap();
    let mut sum: i32 = 0;

    for line in input {
        for (_, [n1, n2]) in reg.captures_iter(line).map(|c| c.extract()) {
            sum += n1.parse::<i32>().expect("Should be valid int") * n2.parse::<i32>().expect("should be valid int");
        }
    }
    println!("Task 1 Sum: {}", sum);
}

fn task2() {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input = input_str.lines();

    let reg = Regex::new(r"mul\(([0-9]+),([0-9]+)\)|don't\(\)|do\(\)").unwrap();

    let mut captures: Vec<regex::Captures<'_>> = Vec::new();
    for line in input {
        for capture in reg.captures_iter(line) {
            captures.push(capture);
        }
    }

    // Tracks whether the program should or should not execute 'mult(x,y)' instructions
    let mut do_state = true;
    
    let mut sum: i32 = 0;
    for capture in captures {
        let instruction: String = capture[0].to_string();
        if instruction == "do()" {
            do_state = true;
            continue;
        }
        if instruction == "don't()" {
            do_state = false;
            continue;
        }
        else {
            if do_state {
                sum += capture[1].parse::<i32>().expect("should be a valid int") * capture[2].parse::<i32>()
                    .expect("should be a valid int");
            }
        }
    }
    println!("Task 2 Sum: {}", sum);
}