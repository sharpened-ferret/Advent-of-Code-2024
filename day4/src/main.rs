use std::fs;

fn main() {
    let input_str = fs::read_to_string("./input").expect("Should read file");
    let input = input_str.lines();

    // Grid stored in format [y][x]
    let mut grid: Vec<Vec<char>> = Vec::new();
    for line in input {
        let row: Vec<char> = line.chars().collect();
        grid.push(row);
    }

    let grid_size = grid.len();
    let mut out_grid = vec![vec![false; grid_size]; grid_size];
    let mut counter = 0;
    let mut x_counter = 0;

    for y in 0..grid_size {
        for x in 0..grid_size {
            if x < grid_size-3 {

                // Checks the horizontal to the right of the current position
                let horizontal = format!("{}{}{}{}", grid[y][x] , grid[y][x+1] , grid[y][x+2] , grid[y][x+3]);
                if horizontal == "XMAS" || horizontal.chars().rev().collect::<String>() == "XMAS" {
                    out_grid[y][x] = true;
                    out_grid[y][x+1]= true;
                    out_grid[y][x+2]= true;
                    out_grid[y][x+3]= true;
                    counter += 1;
                }
            }

            // Checks the vertical below the current position
            if y < grid_size-3 {
                let vertical = format!("{}{}{}{}", grid[y][x] , grid[y+1][x] , grid[y+2][x] , grid[y+3][x]);
                if vertical == "XMAS" || vertical.chars().rev().collect::<String>() == "XMAS" {
                    out_grid[y][x] = true;
                    out_grid[y+1][x]= true;
                    out_grid[y+2][x]= true;
                    out_grid[y+3][x]= true;
                    counter += 1;
                }
            }

            // Checks the two downwards diagonals from the current position
            if x < grid_size-3 && y < grid_size-3 {
                let diagonal = format!("{}{}{}{}", grid[y][x] , grid[y+1][x+1] , grid[y+2][x+2] , grid[y+3][x+3]);
                if diagonal == "XMAS" || diagonal.chars().rev().collect::<String>() == "XMAS" {
                    out_grid[y][x]     = true;
                    out_grid[y+1][x+1] = true;
                    out_grid[y+2][x+2] = true;
                    out_grid[y+3][x+3] = true;
                    counter += 1;
                }
            }
            if x >= 3 && y < grid_size-3 {
                let diagonal = format!("{}{}{}{}", grid[y][x] , grid[y+1][x-1] , grid[y+2][x-2] , grid[y+3][x-3]);
                
                if diagonal == "XMAS" || diagonal.chars().rev().collect::<String>() == "XMAS" {
                    out_grid[y][x]     = true;
                    out_grid[y+1][x-1] = true;
                    out_grid[y+2][x-2] = true;
                    out_grid[y+3][x-3] = true;
                    counter += 1;
                }
            }

            // Checks for X-s of MAS
            if x < grid_size-2 && y < grid_size - 2{
                let x_line_one = format!("{}{}{}", grid[y][x],  grid[y+1][x+1], grid[y+2][x+2]);
                let x_line_two = format!("{}{}{}", grid[y][x+2], grid[y+1][x+1], grid[y+2][x]);
                if (x_line_one == "MAS" || x_line_one == "SAM") && (x_line_two == "MAS" || x_line_two == "SAM") {
                    x_counter += 1;
                }
            }
        }
    }

    // Prints a grid of the used letters, with unused letters replaced by '.'
    for y in 0..grid_size {
        let mut row = "".to_string();
        for x in 0..grid_size {
            if out_grid[y][x] == true {
                row = format!("{}{}", row, grid[y][x]);
            }
            else {
                row = format!("{}.", row);
            }
        }
        println!("{}", row);
    }
    println!("\nXMAS count: {}", counter);
    print!("X-MAS count: {}", x_counter);
}
