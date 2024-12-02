use std::fs;
use itertools::Itertools;

fn main() {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input: Vec<&str> = input_str.lines().collect();

    let mut num_safe = 0;
    let mut num_kinda_safe = 0;
    for line in input.iter() {       
        let values: Vec<i32> = line.split(" ")
            .map(|i: &str| i.parse::<i32>().expect("should be valid ints"))
            .collect();
        if safety_check(&values) {
            num_safe += 1;
        }
        if kinda_safety_check(&values) {
            num_kinda_safe += 1;
        }
    }
    println!("Safe Reports: {}", num_safe);
    println!("Kinda Safe Reports: {}", num_kinda_safe);
}

// Checks safety of provided values (true=safe, false=unsafe)
fn safety_check(values: &[i32]) -> bool {
    // Sets the direction of change (increasing / decreasing), assumes increasing to start
    let mut increasing = true;

    for i in 0..values.len()-1 {
        // Checks for valid directions of change
        if (values[i] < values[i+1]) != increasing {
            if i == 0 {
                increasing = false;
            }
            else {
                return false;
            }
        }

        // Checks for valid magnitudes of change
        let difference = (values[i+1] - values[i]).abs();
        if difference > 3 || difference < 1 {
            return false;
        }
    }
    return true;
}

// Checks safety of provided values (true=safe, false=unsafe)
// One bad value will be tolerated without returning false
fn kinda_safety_check(values: &[i32]) -> bool {
    if safety_check(values) {
        return true;
    } 
    
    // Searches for any safe sets of values, within the one-smaller subsets of the provided values
    let iter = values.into_iter().combinations(values.len()-1);
    for subset in iter {
        println!("Subset: {:?}", subset);
        let tolerated_values: Vec<i32>  = subset.iter().map(|x| **x).collect();
        if safety_check(&tolerated_values) {
            return true;
        }
    }
    return false
}