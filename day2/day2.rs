use std::fs::read_to_string;

fn main() {
    let lines = read_lines("input.txt").into_iter().nth(0).unwrap();
    let ranges: Vec<&str> = lines.split(',').collect();
    let total = ranges.into_iter()
        .fold(0, |acc, range| acc + handle_range(range));
    println!("{}", total);
}

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn handle_range(range: &str) -> i64 {
    let mut acc: i64 =  0;
    let start_str = range.split("-").nth(0).unwrap();
    let end_str = range.split("-").nth(1).unwrap();
    let start: i64 = start_str.parse().unwrap();
    let end: i64 = end_str.parse().unwrap();
    for id in start..end {
        let string = id.to_string();
        if is_repeated_sequence(&string) {
            acc += id;
        }
    }
    acc
}

fn is_repeated_sequence(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    // let len = chars.len();
    // if len % 2 != 0 {
    //     return false;
    // }
    // let half = len / 2;
    // let first_half = &chars[0..half];
    // let second_half = &chars[half..];
    // first_half == second_half
    let n = chars.len();
    for value in 2..=n {
        for len in 1..=n {
            let sequence = &s[0..len];
            let repeated_sequence = sequence.repeat(value);
            if repeated_sequence == s.to_string() { return true; }
        }
    }
    false
}
