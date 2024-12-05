use std::{cmp::Ordering, fs};
fn main() {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input = input_str.lines();

    let mut rules: Vec<(i32, i32)> = Vec::new();
    let mut pages: Vec<Vec<i32>> = Vec::new();

    let mut first_block = true;
    for line in input {
        if line.trim().is_empty() {
            first_block = false;
            continue;
        }

        // Converts the rules into a vector of tuples 
        if first_block {
            let (num1, num2) = line.split_once("|").expect("Should be '|' seperated string");
            rules.push((num1.parse::<i32>().unwrap(), num2.parse::<i32>().expect("Should be valid ints")));
        }
        // Converts the updates into vectors of ints
        else {
            pages.push(line.split(",").map(|p| p.parse::<i32>().expect("Should be valid ints")).collect());
        }
    }

    // Checks each update against all applicable ordering rules
    let mut middle_page_sum = 0;
    let mut updated_middle_pages_sum = 0;
    for update in pages {
        if is_valid_update(&update, &rules) {
            middle_page_sum += update[update.len()/2];
        }
        else {
            let updated = fix_update(&update, &rules);
            updated_middle_pages_sum += updated[update.len()/2];
        }
    }

    println!("Middle Page Sum: {}", middle_page_sum);
    println!("Updated Middle Page Sum: {}", updated_middle_pages_sum);
}

// Checks the provided update meets all provided ordering rules
fn is_valid_update(update: &Vec<i32>, rules: &Vec<(i32, i32)>) -> bool {
    for (num1, num2) in rules {
        if update.contains(&num1) && update.contains(&num2) {
            let pos1 = update.iter().position(|p| p == num1).unwrap();
            let pos2 = update.iter().position(|p| p == num2).unwrap();
            if pos1 > pos2 {
                return false;
            }
        }
    }
    true
}

// Takes an invalid update, and applies the provided ordering rules to it to return a valid update
fn fix_update(update: &Vec<i32>, rules: &Vec<(i32, i32)>) -> Vec<i32>{
    let mut output = update.clone();
    output.sort_by(|a, b| rule_check(a, b, rules));
    output
}

// Implements a comparison ordering to apply the rules to a given pair of values
fn rule_check(a: &i32, b: &i32, rules: &Vec<(i32, i32)>) -> std::cmp::Ordering {
    for &rule in rules {
        if rule.0 == *a && rule.1 == *b {
            return Ordering::Less;
        }
        if rule.1 == *a && rule.0 == *b {
            return Ordering::Greater;
        }
    }
    return Ordering::Equal
}