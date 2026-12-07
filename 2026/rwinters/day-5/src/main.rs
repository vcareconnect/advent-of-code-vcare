use std::println;
use std::char;

#[derive(Debug)]
struct Instruction{
    number: i32,
    from: char,
    to: char,
    instruction: char
}


fn main() {
    // let input_path: &str = "2026/rwinters/day-5/example_input_1";
    let input_path: &str = "2026/rwinters/day-5/puzzel_input";
    let text_lines: Vec<String> = tools::read_file_contents(input_path);
    let instructions: Vec<Instruction> = return_instructions(text_lines);

    let mut results: Vec<i32> = Vec::new();
    let mut total: i32 = 0;
    for combo in tools::variations_of_length(&instructions, 3) {
        // if combo[0].instruction != 'n' {
        //     continue
        // }
        let result = calculate_result(&combo);
        if !results.contains(&result) {
            results.push(result);
        }
        // println!("Result of {:?} = {:?}, totalling {:?}", &combo, result, total)
    }
    for result in results {
        total += result
    }
    println!("Total of instructions = {total}, n-instructions {:?}",  instructions.len())
}

fn calculate_result(instructions: &Vec<&Instruction>) -> i32 {
    let mut result: i32 = 0;
    for instruction in instructions{
        if instruction.instruction == 'n' {
            if result == 0 {
                result = instruction.number;
            } else {
                result *= 10;
                result += instruction.number;
            }
        } else if instruction.instruction == '*' {
            result *= instruction.number;
        } else if instruction.instruction == '/' {
            result /= instruction.number;
        } else if  instruction.instruction == '>' {
            let mut result_str: String = result.to_string();
            result_str = result_str.replace(instruction.from, &instruction.to.to_string());
            result = result_str.parse::<i32>().unwrap();
        } else if instruction.instruction == 'o' {
            result = format!("{result:o}").parse::<i32>().unwrap();
        } else if instruction.instruction == 'b' {
            result /= 10;
        }
    }
    return result
}


fn return_instructions(text_lines: Vec<String>) -> Vec<Instruction> {
    let mut instructions: Vec<Instruction> = Vec::new();
    for line in text_lines {
        let characters: Vec<char> = line.chars().collect();
        if line.contains("*") {
            instructions.push(Instruction{
                number: (characters[1]).to_string().parse::<i32>().unwrap(),
                from: '0',
                to: '0',
                instruction: '*'
            })
        }
        else if line.contains("/") {
            instructions.push(Instruction{
                number: (characters[1]).to_string().parse::<i32>().unwrap(),
                from: '0',
                to: '0',
                instruction: '/'
            })
        }
        else if line.contains("->") {
            instructions.push(Instruction { 
                number: 0, 
                from: characters[0],
                to: characters[3], 
                instruction: '>' }
            )
        }
        else if line.contains("oct") {
            instructions.push(Instruction { number: 0, from: '0', to: '0', instruction: 'o' });
        }
        else if line.contains("bksp") {
            instructions.push(Instruction { number: 0, from: '0', to: '0', instruction: 'b' });
        } else {
            instructions.push(Instruction { 
                number: characters[0].to_string().parse::<i32>().unwrap(), 
                from: '0', 
                to: '0', 
                instruction: 'n' }
            )
        }
    }
    return instructions
}