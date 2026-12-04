use std::collections::{HashMap, HashSet};

use tools::Coordinate;

fn main() {
    let input_path = "2026/rwinters/day-3/puzzel_input";
    let text_lines = tools::read_file_contents(input_path);
    let coordinates = get_tree_coordinates(&text_lines);

    count_squares_unrotated(&coordinates);
    count_squares_rotate(&coordinates);
}

fn count_squares_unrotated(coordinates: &[Coordinate]) {
    let points: HashSet<(i32, i32)> = coordinates.iter().map(|c| (c.x, c.y)).collect();
    let mut rows: HashMap<i32, Vec<i32>> = HashMap::new();
    for c in coordinates {
        rows.entry(c.y).or_default().push(c.x);
    }
    for xs in rows.values_mut() {
        xs.sort();
    }

    let mut total_squares = 0;

    for (&y, xs) in &rows {
        for (i, &x1) in xs.iter().enumerate() {
            for &x2 in &xs[i + 1..] {
                let d = x2 - x1;
                // (x1, y) and (x2, y) are the top edge; check the bottom edge
                if points.contains(&(x1, y + d)) && points.contains(&(x2, y + d)) {
                    total_squares += 1;
                }
            }
        }
    }

    println!("Total squares found (part a) {total_squares}");
}

fn count_squares_rotate(coordinates: &[Coordinate]) {
    let points: HashSet<(i32, i32)> = coordinates.iter().map(|c| (c.x, c.y)).collect();

    let mut total_squares = 0;

    // Every ordered pair (a, b) with b strictly right of a and above it
    // is treated as the top edge of a candidate rotated square.
    for (i, a) in coordinates.iter().enumerate() {
        for b in &coordinates[i + 1..] {
            if !(b.x > a.x && b.y >= a.y) {
                continue;
            }
            // Rotated distance from a to b: dx = b.x - a.x, dy = b.y - a.y.
            // Rotating this vector 90 degrees clockwise gives the other two corners.
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            let bl = (a.x - dy, a.y + dx);
            let br = (a.x + dx - dy, a.y + dy + dx);

            if points.contains(&bl) && points.contains(&br) {
                total_squares += 1;
            }
        }
    }

    println!("Total rotated squares (part b) {total_squares}");
}

fn get_tree_coordinates(text_lines: &[String]) -> Vec<Coordinate> {
    let mut coordinates = Vec::new();
    for (y, line) in text_lines.iter().enumerate() {
        for (x, byte) in line.bytes().enumerate() {
            if byte == b'#' {
                coordinates.push(Coordinate { x: x as i32, y: y as i32 });
            }
        }
    }
    coordinates
}