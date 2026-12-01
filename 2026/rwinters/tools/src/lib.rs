use std::{fs::read_to_string, process::exit};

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