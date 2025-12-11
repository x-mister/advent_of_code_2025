use std::fs::read_to_string;

fn main() {
    let lines = read_lines("input.txt")
}

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}
