use std::fs;

fn main() {
    let mut content =
        fs::read_to_string("src/data.txt").expect("Something went wrong reading the file");
    // "obbvb";
    // "vvvvvv";
    content = content.replace("\n", "");

    let mut current_position = 'r';
    let mut distance: i32 = 0;
    for c in content.chars() {
        let mut moved = false;
        while c != current_position || !moved {
            current_position = next(current_position);
            distance += 1;
            moved = true;
        }
    }

    println!("Traveled Distance {}", distance);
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
