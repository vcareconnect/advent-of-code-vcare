use std::{println};

fn main() {
    let input_path: &str = "2026/rwinters/day-4/example_input_1";
    // let input_path: &str = "2026/rwinters/day-4/puzzel_input";
    let text_lines: Vec<String> = tools::read_file_contents(input_path);
    let mut min_instructions: i32 = 0;
    for line in text_lines.iter(){
        min_instructions += get_min_instructions_of_line(line)
    }
    println!("minimum number of instructions (part a) {min_instructions}")
}

fn get_min_instructions_repeated(line: &String) -> i32 {
    let characters: Vec<char> = line.chars().collect();
    let first_char = characters[0];
    let repitition_size = characters[1..].iter().position(|&c| c == first_char).unwrap_or(characters.len()) + 1;

    println!();

    return 0;
}

fn get_min_instructions_of_line(line: &String) -> i32 {
    let question_character: char = '?' as char;

    let length:usize = line.len();
    let mut unique_letters_noq: Vec<char> = Vec::new();
    let mut unique_letters: Vec<char> = Vec::new();
    let characters: Vec<char> = line.chars().collect();
    let question_index = characters.iter().position(|&c| c == question_character).unwrap_or(0);
    let mut instruction_prefix: Vec<char> = Vec::new();
    for character in characters[0..question_index].into_iter() {
        instruction_prefix.push(*character);
    }

    for character in characters[question_index..].into_iter(){
        if !(unique_letters_noq.contains(&character)) {
            if character != &question_character {
                unique_letters_noq.push(*character);
            }
        }
        if !(unique_letters.contains(&character)) {
            unique_letters.push(*character);
        }
    }
    if unique_letters.len() == 1 && unique_letters[0] == question_character {
        println!("Minimum number of instructions for {:?} = {:?}, instruction = {:?}", line, 1, question_character);
        return 1
    }

    let repeated_unique_letters: Vec<char> = unique_letters_noq.iter().cycle().take(length / 2).copied().collect();
    for instruction in tools::variations_from_length_down(&repeated_unique_letters) {
        print!("{:?}", instruction);
        let repeated_instruction: Vec<&char> = instruction.iter().cycle().take(length).copied().collect();
        println!(" Copied characters, {:?}", repeated_instruction);
        if test_instructions_match(&characters, &repeated_instruction) {
            println!("Minimum number of instructions for {:?} = {:?}, instruction = {:?}", line, instruction.len(), instruction);
            return instruction.len() as i32;
        }
    }
    return 0
}

fn test_instructions_match(characters: &[char], instructions: &[&char]) -> bool {

    for (i, character) in instructions.iter().enumerate(){
        let instruction_character: char = **character;
        let test_character: char = characters[i];
        let question_character: char = '?' as char;
        if test_character != question_character {
            if  test_character != instruction_character {
                return false
            }
        }
    }
    return true
}
