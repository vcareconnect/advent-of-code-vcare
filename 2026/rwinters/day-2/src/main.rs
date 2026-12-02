use std::ops::Index

fn main() {
    let color_order: Vec<&str> = vec!["r", "o", "y", "g", "b", "v"];
    let input_path: &str = "2026/rwinters/day-2/example_input_1";
    // let input_path: &str = "2026/rwinters/day-2/puzzel_input";
    let text_lines: Vec<String> = tools::read_file_contents(input_path);
    println!("{:?}", text_lines);
}

fn get_steps_to_next_pos(color_order: Vec<&str>, target_letter: &str, current_pos: i32) -> (i32, i32) {
    let color_order_len: i32 = color_order.len() as i32
    let mut index_of_target_letter: i32 = color_order.iter().position(|&r| r == target_letter).unwrap_or_default() as i32;
    let steps_taken: i32;

    if current_pos >= index_of_target_letter {

        index_of_target_letter += color_order_len
    }
    if current_pos < index_of_target_letter {
        steps_taken = index_of_target_letter - current_pos;
        current_pos = index_of_target_letter;
    } else {

    }

    return (current_pos, steps_taken)

}
