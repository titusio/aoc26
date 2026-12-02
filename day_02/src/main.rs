use std::{collections::HashSet, fs, ops::Add};

fn main() {
    let mut content =
        fs::read_to_string("src/data.txt").expect("Something went wrong reading the file");
    // "roygbvroygbvroygbv".to_string();

    content = content.replace("\n", "");

    let distance = move_robot(&content, 'r');
    println!("Traveled Distance {}", distance);

    let optimized = optimize(&content);
    let optimized_distance = move_robot(&optimized, 'r');
    println!("Travelled an optimized distance of {}", optimized_distance);
}

fn move_robot(instructions: &String, start: char) -> i32 {
    let mut distance = 0;

    let mut current_position = start;

    for c in instructions.chars() {
        let mut moved = false;
        while c != current_position || !moved {
            current_position = next(current_position);
            distance += 1;
            moved = true;
        }
    }
    return distance;
}

fn next(c: char) -> char {
    match c {
        'r' => 'o',
        'o' => 'y',
        'y' => 'g',
        'g' => 'b',
        'b' => 'v',
        'v' => 'r',
        _ => panic!("Unnown character"),
    }
}

fn distance_to(current: char, target: char) -> i32 {
    move_robot(&target.to_string(), current)
}

fn optimize(instructions: &String) -> String {
    let mut current_char = 'r';

    let mut instruction_chars: Vec<char> = instructions.chars().collect();
    let mut unique: HashSet<char> = instructions.chars().collect();

    let mut optimized_chars: Vec<char> = vec![];

    while instruction_chars.len() != 0 {
        let mut best_char = current_char;
        let mut best_distance = 0;
        for u in &unique {
            let d = distance_to(current_char, *u);
            if d > best_distance {
                best_distance = d;
                best_char = *u;
            }
        }

        let count = instruction_chars
            .iter()
            .filter(|&&c| c == best_char)
            .count();

        optimized_chars.extend(std::iter::repeat_n(best_char, count));
        current_char = best_char;
        instruction_chars.retain(|&c| c != best_char);
        unique.remove(&best_char);
    }

    let o: String = optimized_chars.iter().collect();
    return o;
}
