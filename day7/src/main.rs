mod node;

use std::fs;
use node::Node;


fn main() {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input = input_str.lines();

    let mut test_values: Vec<i64> = Vec::new();
    let mut calibration_nums: Vec<Vec<i64>> = Vec::new();

    for line in input {
        let type_split: Vec<&str> = line.split(": ").collect();
        test_values.push(type_split[0].parse::<i64>().expect("should be a valid int"));
        calibration_nums.push(
            type_split[1].split(" ").map(|n| n.parse::<i64>()
            .expect("should be a valid int")).collect()
        );
    }

    let mut total_calibration_result = 0;
    let mut total_calibration_result_t2 = 0;
    for i in 0..test_values.len() {
        let test_value = test_values[i];
        let input_nums = &calibration_nums[i];

        // Creates a tree of all possible equation results
        let mut root_node = Node::new(input_nums[0]);
        calibrate_node(&mut root_node, &input_nums[1..].to_vec());
        let node_results = root_node.get_leaves();

        let mut root_node_t2 = Node::new(input_nums[0]);
        calibrate_node_t2(&mut root_node_t2, &input_nums[1..].to_vec());
        let node_results_t2 = root_node_t2.get_leaves();

        // Checks if any of the operator paths yielded the correct result
        if node_results.contains(&test_value) {
            total_calibration_result += test_value;
        }
        if node_results_t2.contains(&test_value) {
            total_calibration_result_t2 += test_value;
        }
    }

    println!("Total Calibration Result: {}", total_calibration_result);
    println!("Total Calibration Result T2: {}", total_calibration_result_t2);
}


// Takes a starting node and vector of values, and recursively creates child nodes for all L->R addition/multiplication operator paths 
fn calibrate_node(curr_node: &mut Node, calibration_nums: &Vec<i64>){
    if calibration_nums.len() > 0 {
        let curr_value = curr_node.value();
        let mut new_nodes: Vec<Node> = Vec::new();
        new_nodes.push(
            Node::new(curr_value * calibration_nums[0])
        );
        new_nodes.push(
            Node::new(curr_value + calibration_nums[0])
        );

        let reduced_calibration = calibration_nums[1..].to_vec();
        for mut node in new_nodes {
            calibrate_node(&mut node, &reduced_calibration);
            curr_node.add_child(node);
        }
    }
}

fn calibrate_node_t2(curr_node: &mut Node, calibration_nums: &Vec<i64>){
    if calibration_nums.len() > 0 {
        let curr_value = curr_node.value();
        let mut new_nodes: Vec<Node> = Vec::new();
        new_nodes.push(
            Node::new(curr_value * calibration_nums[0])
        );
        new_nodes.push(
            Node::new(curr_value + calibration_nums[0])
        );
        new_nodes.push(
            Node::new(
                format!("{}{}", curr_value, calibration_nums[0]).parse::<i64>().expect("should be a valid int")
            )
        );

        let reduced_calibration = calibration_nums[1..].to_vec();
        for mut node in new_nodes {
            calibrate_node_t2(&mut node, &reduced_calibration);
            curr_node.add_child(node);
        }
    }
}