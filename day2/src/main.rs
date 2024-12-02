use std::fs;

fn main() {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input: Vec<&str> = input_str.lines().collect();

    let mut num_safe = 0;
    for line in input.iter() {       
        let values: Vec<i32> = line.split(" ")
            .map(|i: &str| i.parse::<i32>().expect("should be valid ints"))
            .collect();
        if safety_check(values) {
            num_safe += 1;
        }
    }
    println!("Safe Reports: {}", num_safe);
}


fn safety_check(values: Vec<i32>) -> bool {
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