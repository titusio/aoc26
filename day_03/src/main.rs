use std::{collections::HashSet, fs};

#[derive(PartialEq, Eq, Hash)]
struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

fn get_trees(content: String) -> HashSet<Point> {
    let lines: Vec<&str> = content.lines().collect();

    let mut trees: HashSet<Point> = HashSet::new();

    for line in 0..lines.len() {
        let l = lines[0];

        if l.is_empty() {
            continue;
        }

        let chars: Vec<char> = l.chars().collect();
        for c in 0..chars.len() {
            let tree = chars[c] == '#';
            if tree {
                trees.insert(Point::new(line as i32, c as i32));
            }
        }
    }

    trees
}

fn main() {
    let content =
        fs::read_to_string("src/test.txt").expect("Something went wrong reading the file");

    let trees = get_trees(content);

    println!("Found {} trees", trees.len())
}
