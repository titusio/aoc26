use std::{collections::HashSet, fs};

#[derive(PartialEq, Eq, Hash, Debug)]
struct Point {
    pub x: i32,
    pub y: i32,
}

impl std::fmt::Display for Point {
    fn fmt(&self, _f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Ok(print!("({}, {})", self.x, self.y))
    }
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

fn get_trees(content: String, width: &mut i32, height: &mut i32) -> HashSet<Point> {
    let lines: Vec<&str> = content.lines().collect();

    let mut trees: HashSet<Point> = HashSet::new();

    *width = lines[0].len() as i32;
    *height = lines.len() as i32;

    for line in 0..lines.len() {
        let l = lines[line];

        if l.is_empty() {
            continue;
        }

        let chars: Vec<char> = l.chars().collect();
        for c in 0..chars.len() {
            let tree = chars[c] == '#';
            if tree {
                let p = Point::new(c as i32, line as i32);
                trees.insert(p);
            }
        }
    }

    trees
}

fn count_squares(width: &i32, height: &i32, trees: &HashSet<Point>) -> i32 {
    let mut squares = 0;

    for t in trees.iter() {
        for x in (t.x + 1)..*width {
            let other = Point::new(x, t.y);
            if !trees.contains(&other) {
                continue;
            }

            let length = x - t.x;

            let t_pair = Point::new(t.x, t.y + length);
            let other_pair = Point::new(other.x, t.y + length);

            if trees.contains(&t_pair) && trees.contains(&other_pair) {
                squares += 1;
            }
        }
    }

    return squares;
}

fn count_rotated_squares(width: &i32, height: &i32, trees: &HashSet<Point>) -> i32 {
    let mut result = 0;
    for tree_a in trees.iter() {
        for tree_b in trees.iter() {
            if tree_a == tree_b {
                continue;
            }

            if tree_a.x >= tree_b.x || tree_a.y <= tree_b.y {
                continue;
            }

            let dir_x = tree_b.x - tree_a.x;
            let dir_y = tree_b.y - tree_a.y;

            let pair_a = Point::new(tree_a.x - dir_y, tree_a.y - dir_x);
            let pair_b = Point::new(tree_b.x - dir_y, tree_b.y - dir_x);

            if trees.contains(&pair_a) && trees.contains(&pair_b) {
                result += 1;
            }
        }
    }

    return result;
}

fn main() {
    let content =
        fs::read_to_string("src/test.txt").expect("Something went wrong reading the file");

    let mut width: i32 = 0;
    let mut height: i32 = 0;
    let trees = get_trees(content, &mut width, &mut height);

    let squares = count_squares(&width, &height, &trees);
    let rotated_squares = count_rotated_squares(&width, &height, &trees);
    println!("Found {} squares", squares);
    println!("Found {} rotated squares", rotated_squares);
}
