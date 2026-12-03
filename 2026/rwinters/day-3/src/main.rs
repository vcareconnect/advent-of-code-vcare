use std::println;

use tools::Coordinate;

fn main() {
    // let input_path: &str = "2026/rwinters/day-3/example_input_3";
    let input_path: &str = "2026/rwinters/day-3/puzzel_input";
    let text_lines: Vec<String> = tools::read_file_contents(input_path);
    let coordinates: Vec<tools::Coordinate> = get_tree_coordinates(&text_lines);
    let size = &text_lines.len();

    count_squares_unrotated(&coordinates);

}

fn count_squares_rotate(coordinates: &[tools::Coordinate], size: &usize) {
    let mut total_squares: = 0;

}

fn count_squares_unrotated(coordinates: &[tools::Coordinate]) {
    let mut total_squares = 0;

    for coordinate in coordinates{
        let distances: Vec<u32> = return_x_distance_for_coordinate(&coordinates, &coordinate);
        for distance in distances{
            let top_right: Option<&Coordinate> = coordinates.iter().find(|&coord| coord.y == coordinate.y && coord.x == (coordinate.x + distance));
            let bottom_left: Option<&Coordinate> = coordinates.iter().find(|&coord| (coord.y == coordinate.y + distance) && coord.x == coordinate.x);
            let bottom_right: Option<&Coordinate> = coordinates.iter().find(|&coord| (coord.y == coordinate.y + distance) && (coord.x == coordinate.x + distance));

            if top_right.is_some() && bottom_left.is_some() && bottom_right.is_some(){
                total_squares += 1;
            }
        }
    }
    println!("Total squares found (part a) {total_squares}")
}

fn return_x_distance_for_coordinate(coordinates: &[tools::Coordinate], coordinate: &tools::Coordinate) -> Vec<u32>{
    let mut distances: Vec<u32> = Vec::new();
    let mut coordinates_on_same_y: Vec<tools::Coordinate> = Vec::new();

    let coordinate_x: u32 = coordinate.x;

    for coord in coordinates.into_iter().filter(|&coord| coord.y == coordinate.y && coord.x > coordinate.x) {
        coordinates_on_same_y.push(coord.clone());
    }
    for coord in coordinates_on_same_y{
        let distance = coord.x - coordinate_x;
        distances.push(distance);
    }


    return distances
}

fn get_tree_coordinates(text_lines: &Vec<String>) -> Vec<tools::Coordinate>{
    let mut coordinates: Vec<tools::Coordinate> = Vec::new();
    let mut x: u32 = 0;
    let mut y: u32 = 0;
    for line in text_lines {
        let mut letters: Vec<String> = tools::split_string_to_vec_string(line);
        letters.retain(|r: &String| r == "#" || r == ".");

        x = 0;
        for letter in letters{
            if letter == "#"{
                coordinates.push(tools::Coordinate{x, y});
            }
            x += 1
        }
        y += 1;
    }
    return coordinates
}
