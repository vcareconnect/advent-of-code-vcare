use std::{fs::read_to_string, process::exit};
use std::collections::HashMap;

fn main() {
    // let input_path: &str = "example_input";
    let input_path: &str = "puzzel_input";
    let file_content = match read_file(input_path) {
        Ok(content) => content,
        Err(_) => unreachable!()
    };
    let text_lines: Vec<&str> = file_content.split('\n').collect();
    let mut numbers_map = HashMap::new();
    let mut count_vec: Vec<_>;
    for number in text_lines {
        if !numbers_map.contains_key(number){
            numbers_map.insert(
                number,
                1
            );
        } else {
            numbers_map.entry(number).and_modify(|amount| *amount += 1).or_insert(1);
        };
    }
    count_vec = numbers_map.iter().collect();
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

fn read_file(path: &str) -> Result<String, std::io::Error>{
    match read_to_string(path) {
        Ok(content) => Ok(content),
        Err(err) => {
            eprintln!("Error read file from path {}: {}", path, err);
            exit(1)
        }
    }
}