use std::{fs::read_to_string, process::exit};
use std::collections::HashMap;
use itertools::Itertools;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Coordinate {
    pub x: i32,
    pub y: i32,
}

pub fn read_file_contents(path: &str) -> Vec<String> {
    let file_content = match read_file(path) {
        Ok(content) => content,
        Err(_) => unreachable!()
    };
    file_content.split('\n').map(|s| s.to_string()).collect()

}

pub fn read_file(path: &str) -> Result<String, std::io::Error> {
    match read_to_string(path) {
        Ok(content) => Ok(content),
        Err(err) => {
            eprintln!("Error read file from path {}: {}", path, err);
            exit(1)
        }
    }
}

pub fn count_occurences(text_lines: Vec<String>) -> HashMap<String, i32>{
    let mut numbers_map: HashMap<String, i32> = HashMap::new();
    for number in text_lines {
        if !numbers_map.contains_key(&number){
            numbers_map.insert(
                number,
                1
            );
        } else {
            numbers_map.entry(number).and_modify(|amount| *amount += 1).or_insert(1);
        };
    }
    return numbers_map
}

pub fn split_string_to_vec_string(text: &String) -> Vec<String> {
    return Vec::from_iter(text.split("").map(String::from))
}

pub fn variations_up_to_length<T>(items: &[T]) -> impl Iterator<Item = Vec<&T>> {
    (1..=items.len()).flat_map(|n| {
        std::iter::repeat(items.iter()).take(n).multi_cartesian_product()
    })
}

pub fn variations_from_length_down<T>(items: &[T]) -> impl Iterator<Item = Vec<&T>> {
    (1..=items.len()).rev().flat_map(|n| {
        std::iter::repeat(items.iter()).take(n).multi_cartesian_product()
    })
}

pub fn variations_of_length<T>(items: &[T], n: usize) -> impl Iterator<Item = Vec<&T>> {
    std::iter::repeat(items.iter()).take(n).multi_cartesian_product()
}