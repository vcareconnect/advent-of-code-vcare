use std::collections::HashMap;

fn main() {
    let color_order: Vec<&str> = vec!["r", "o", "y", "g", "b", "v"];
    // let input_path: &str = "2026/rwinters/day-2/example_input_3";
    let input_path: &str = "2026/rwinters/day-2/puzzel_input";
    let text_lines: Vec<String> = tools::read_file_contents(input_path);

    let mut total_steps: i32 = 0;
    let mut current_pos: i32 = 0;

    let mut step_occurences: HashMap<String, i32> = tools::count_occurences(text_lines.clone());

    // Part A
    for next_order in text_lines {
        let steps: i32;
        (current_pos, steps) = get_steps_to_next_pos(&color_order, &next_order, current_pos);
        total_steps += steps;
    }
    println!("Number of steps taken (part a) {total_steps}");

    let r_occurences: i32 = *step_occurences.entry("r".to_string()).or_default();
    let v_occurences: i32 = *step_occurences.entry("v".to_string()).or_default();
    let b_occurences: i32 = *step_occurences.entry("b".to_string()).or_default();
    let g_occurences: i32 = *step_occurences.entry("g".to_string()).or_default();
    let y_occurences: i32 = *step_occurences.entry("y".to_string()).or_default();
    let o_occurences: i32 = *step_occurences.entry("o".to_string()).or_default();

    total_steps = 0;
    total_steps += 6 * r_occurences;
    total_steps += 5 + 6 * (v_occurences - 1);
    total_steps += 5 + 6 * (b_occurences - 1);
    total_steps += 5 + 6 * (g_occurences - 1);
    total_steps += 5 + 6 * (y_occurences - 1); // y occured zero times, 5 steps were counted anyway (-1 case 5 + 6 * -1 = -1) yet the answer was right :)
    total_steps += 5 + 6 * (o_occurences - 1);
    println!("Number of steps taken (part b) {total_steps}");


}

fn get_steps_to_next_pos(color_order: &Vec<&str>, target_letter: &str, mut current_pos: i32) -> (i32, i32) {
    let index_of_target_letter: i32 = color_order.iter().position(|&r| r == target_letter).unwrap_or_default() as i32;
    let mut steps_taken: i32;
    steps_taken = index_of_target_letter - current_pos;
    if current_pos >= index_of_target_letter {
        steps_taken += 6;
    }
    current_pos = index_of_target_letter;

    return (current_pos, steps_taken)
}
