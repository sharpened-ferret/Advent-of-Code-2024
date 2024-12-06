use std::fs;

fn main() {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input = input_str.lines();

    // Map grid in [y][x]
    let mut map: Vec<Vec<char>> = Vec::new();

    // Coordinate of the guard in (x,y)
    let mut guard_pos: (usize, usize) = (0, 0);
    // Direction of guard in (Δx, Δy), right is positive, down is positive
    let mut guard_dir: (isize, isize) = (0, -1);

    for line in input {
        let row: Vec<char> = line.chars().collect();
        for i in 0..row.len() {
            if row[i] == '^' {
                guard_pos = (i.try_into().unwrap(), map.len().try_into().unwrap());
            }
        }
        map.push(row);
    }

    let mut visited_positions: Vec<Vec<bool>> = vec![vec![false; map[0].len()]; map.len()];

    // Sets values from the guard's starting position
    visited_positions[guard_pos.1][guard_pos.0] = true;
    let mut distinct_pos = 1;

    let mut guard_gone = false;

    // Keeps moving the guard until they have left the map
    while !guard_gone {
        // Contains the guard's theoretical position (including negative values for off-map positions)
        let new_guard_x_y: (isize, isize) = 
            (guard_pos.0 as isize + guard_dir.0, guard_pos.1 as isize + guard_dir.1);

        // Contains the guard's actual new position (if they haven't left the map)
        let new_guard_pos: (usize, usize);

        //Checks if the guard has left the map
        if new_guard_x_y.0 < 0 || new_guard_x_y.0 > (map[0].len()-1) as isize || new_guard_x_y.1 < 0 || new_guard_x_y.1 > (map.len()-1) as isize {
            guard_gone = true;
            continue;
        }
        else {
            new_guard_pos = (new_guard_x_y.0 as usize, new_guard_x_y.1 as usize)
        }
        
        // Rotates the guard if the are about to hit an obstacle
        if map[new_guard_pos.1][new_guard_pos.0] == '#' {
            guard_dir = (
                // reduction of x*cos270 - y*sin270
                guard_dir.1*-1,
                // reduction of x*sin270 + y*cos270
                guard_dir.0
            );
        }
        // Updates the guard's position and the distinct position counter
        else {
            guard_pos = new_guard_pos;
            if !visited_positions[guard_pos.1][guard_pos.0] {
                distinct_pos += 1;
            }
            visited_positions[guard_pos.1][guard_pos.0] = true;
        }

    }

    
    print_map(&map, &visited_positions);

    println!("Guard Starting Pos: {:?}", guard_pos);
    println!("Distinct Positions: {}", distinct_pos);
}


// Prints a visualisation of the guard's route around the map
fn print_map(map: &Vec<Vec<char>>, visited_positions: &Vec<Vec<bool>>) {
    println!("------------------------\nMAP\n------------------------");
    for i in 00..map.len() {
        let mut line_str = "".to_string();
        for j in 0..map[i].len() {
            if visited_positions[i][j] {
                line_str = format!("{}X", line_str);
            } 
            else {
                line_str = format!("{}{}", line_str, map[i][j]);
            }
        }
        println!("{}", line_str);
    }
    println!("");
}