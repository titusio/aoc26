use std::fs;

fn main() {
    let mut content =
        fs::read_to_string("src/data.txt").expect("Something went wrong reading the file");
    // "obbvb";
    // "vvvvvv";
    content = content.replace("\n", "");

    let distance = move_robot(content);
    println!("Traveled Distance {}", distance);
}

fn move_robot(instructions: String) -> i32 {
    let mut distance = 0;

    let mut current_position = 'r';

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
