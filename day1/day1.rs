use std::fs::read_to_string;

fn main() {
    let lines = read_lines("input.txt");
    let initial: i64 = 50;
    let mut last_pos = initial;
    let mut password: i64 = 0;
    // let password: i64 = lines.into_iter()
    //     .fold(vec![initial], |mut acc, line| {
    //         let last_pos = *acc.last().unwrap();
    //         let new_pos = rotate(last_pos, line);
    //         acc.push(new_pos);
    //         acc
    //     })
    //     .into_iter()
    //     .fold(0, |acc, pos| if pos == 0 { acc + 1 } else { acc });
    for line in lines {
        let (new_pos, passes) = rotate(last_pos, line);
        last_pos = new_pos;
        password += passes;
        // if new_pos == 0 { password += 1; }
    }
    println!("Password: {}", password);
}

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn rotate(last_pos: i64, rotation: String) -> (i64, i64) {
    let direction = rotation.chars().next().unwrap();
    let steps_str = remove_first_char(&rotation);
    let steps: i64 = steps_str.parse().unwrap();
    let (new_pos, passes) = match direction  {
        'L' => turn_dial(last_pos, -steps),
        'R' => turn_dial(last_pos, steps),
        _ => (5000, 0)
    };
    println!("{} - {} -> {}", last_pos, rotation, new_pos);
    if new_pos == 0 { println!("DING DING DING!"); }
    (new_pos, passes)
}

fn turn_dial(last_pos: i64, steps: i64) -> (i64, i64) {
    let mut wraps = 0;
    let mut pos = last_pos + steps;
    while pos >= 100 { pos -= 100; wraps += 1; }
    while pos < 0 { pos += 100; wraps += 1; }
    if pos >= 100 { println! ("Whoa there! pos: {}", pos); }
    (pos, wraps)
}

fn remove_first_char(s: &str) -> &str {
    let mut chars = s.chars();
    chars.next();
    chars.as_str()
}
