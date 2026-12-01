fn main() {
    let input_path: &str = "2026/rwinters/day-2/example_input";
    // let input_path: &str = "2026/rwinters/day-2/puzzel_input";
    let text_lines: Vec<String> = tools::read_file_contents(input_path);
    println!("{:?}", text_lines);
}
