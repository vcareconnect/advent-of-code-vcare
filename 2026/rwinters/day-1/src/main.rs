use std::collections::HashMap;
use tools;

fn main() {
    // let input_path: &str = "example_input";
    let input_path: &str = "2026/rwinters/day-1/puzzel_input";
    let text_lines: Vec<String> = tools::read_file_contents(input_path);
    let numbers_map: HashMap<String, i32> = tools::count_occurences(text_lines);
    let mut count_vec: Vec<_> = numbers_map.iter().collect();
    
    count_vec.sort_by(|a, b| b.1.cmp(a.1));
    let mut count = 0;
    let max = 3;
    let mut running_multiplier = 1;
    for (number, _amount) in &count_vec {
        if count < max {
            let int_number = number.parse::<i32>().unwrap();
            running_multiplier *= int_number;
            count += 1;
        }
    }
    println!("part a: {running_multiplier}");

    count_vec.sort_by(|b, a| b.1.cmp(a.1));
    println!("{:?}", count_vec);
    let mut count = 0;
    let max = 3;
    let mut running_multiplier = 1;
    for (number, _amount) in &count_vec {
        if count < max {
            let int_number = number.parse::<i32>().unwrap();
            running_multiplier *= int_number;
            count += 1;
        }
    }
    println!("part b: {running_multiplier}");
}

