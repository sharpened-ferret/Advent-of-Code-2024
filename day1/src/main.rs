use std::fs;

// Computes the total distance between the two lists
fn main() {
    let input_lists = load_input();

    // // Example problem lists
    // let mut list_1: [i32; 6] = [3, 4, 2, 1, 3, 3];
    // let mut list_2: [i32; 6]  = [4, 3, 5, 3, 9, 3];

    let mut list_1 = input_lists.0;
    let mut list_2 = input_lists.1;
    list_1.sort();
    list_2.sort();

    let mut total_distance: i32 = 0;
    for number in 0..list_1.len() {
        let distance: i32 = (list_1[number] - list_2[number]).abs();
        total_distance += distance;
    }
    println!("Total Distance: {}", total_distance);


    //Task 2
    let mut similarity_score = 0;
    for number in list_1.iter() {
        let commonality = list_2.iter().filter(|&n| *n == *number).count();
        similarity_score += number * commonality as i32;
    }
    println!("Similarity Score: {}", similarity_score);
}

// Parses the input file to two vectors of i32s
fn load_input() -> (Vec<i32>, Vec<i32>) {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input: Vec<&str> = input_str.split("\n").collect();
    
    let mut list_1: Vec<i32> = Vec::new();
    let mut list_2: Vec<i32> = Vec::new();
    for line_num in 0..input.len() {
        let numbers: Vec<&str> = input[line_num].split("   ").collect();
        list_1.push(numbers[0].parse::<i32>().expect("Should all be valid ints"));
        list_2.push(numbers[1].parse::<i32>().expect("Should all be valid ints"));
    }
    return (list_1, list_2)
}