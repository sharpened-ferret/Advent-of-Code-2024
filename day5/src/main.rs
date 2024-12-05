use std::fs;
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
    for update in pages {
        let mut valid = true;
        for (num1, num2) in &rules {
            if update.contains(&num1) && update.contains(&num2) {
                let pos1 = update.iter().position(|p| p == num1).unwrap();
                let pos2 = update.iter().position(|p| p == num2).unwrap();
                if pos1 > pos2 {
                    valid = false;
                    break;
                }
            }
        }
        if valid {
            let middle_page = update[update.len()/2];
            println!("{}",middle_page);
            middle_page_sum += middle_page;
        }
    }

    println!("Middle Page Sum: {}", middle_page_sum);
}
