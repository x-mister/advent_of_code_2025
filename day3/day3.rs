use std::fs::read_to_string;

fn main() {
    let lines = read_lines("input.txt");
    // for line in lines {
    //     println!("{}", line);
    //     let number = find_numbers(&line);
    //     println!("{}", number);
    // }
    let result = lines
        .into_iter()
        .fold(0, |acc, line| acc + find_numbers(&line));
    println!("{}", result);
}

fn find_numbers(line: &str) -> u32 {
    let digits: Vec<u32> = line
        .chars()
        .map(|c| c.to_digit(10).unwrap())
        .collect();
    let len = digits.len() - 1;
    let mut max_digit = digits[len];
    let mut max_num = 0;

    for i in (0..len).rev() {
        let current = digits[i];
        let num = current * 10 + max_digit;
        max_num = max_num.max(num);
        max_digit = max_digit.max(current);
    }
    max_num
}

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}
