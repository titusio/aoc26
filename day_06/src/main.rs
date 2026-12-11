use std::{
    collections::{HashMap, HashSet},
    fs, vec,
};

use rusttype::{Point, Vector};

fn main() {
    // let input = "
    //         7-8
    //         6-9,8
    //         1-4,6
    //         5-7,6,2
    //         9-2,4
    //         3-1
    //         8-3
    //         ".to_string();

    let input = fs::read_to_string("./src/data.txt").unwrap();
    let pairs = parse_input(input.as_str());
    let corners: HashSet<i32> = find_by_partners(&pairs, 2).into_iter().collect();
    let edges: HashSet<i32> = find_by_partners(&pairs, 3).into_iter().collect();

    let length = (edges.len() / 4) + 2;

    let mut points: HashMap<Point<i32>, i32> = HashMap::new();

    create_frame(&pairs, &corners, &edges, &mut points);
    fill_inner(&pairs, &corners, &edges, &mut points, length);

    let center = length / 2;
    println!("{}", center);
    draw(&points, length);
    println!(
        "Center ({:?}) element is {}",
        center,
        &points
            .get(&Point {
                x: center as i32,
                y: center as i32
            })
            .unwrap()
    );
}

fn parse_input(input: &str) -> HashMap<i32, HashSet<i32>> {
    let lines = input.split("\n");

    let mut pairs: HashMap<i32, HashSet<i32>> = HashMap::new();

    for l in lines {
        if l.trim().is_empty() {
            continue;
        }

        let mut components = l.trim().split("-");
        let number = components
            .next()
            .expect("Can't find the target number, string might be of wrong format");

        let partners: Vec<&str> = components
            .next()
            .expect("Cannot find other numbers")
            .split(",")
            .collect();

        let partner_nums: Vec<i32> = partners
            .iter()
            .map(|s| s.parse().expect("Failed to parse pair number"))
            .collect();

        let num: i32 = number.parse().expect("Failed to parse numer of line");

        // initialize pairs with this number
        pairs
            .entry(num)
            .and_modify(|pairs| pairs.extend(partner_nums.iter()))
            .or_insert(partner_nums.iter().map(|n| *n).collect());

        // add starting number of line to all other numbers
        for n in partner_nums {
            pairs
                .entry(n)
                .and_modify(|pairs| {
                    pairs.insert(num);
                })
                .or_insert(HashSet::from([num]));
        }
    }

    return pairs;
}

fn create_frame(
    pairs: &HashMap<i32, HashSet<i32>>,
    corners: &HashSet<i32>,
    edges: &HashSet<i32>,
    points: &mut HashMap<Point<i32>, i32>,
) {
    let directions = vec![
        Vector { x: 1, y: 0 },
        Vector { x: 0, y: 1 },
        Vector { x: -1, y: 0 },
        Vector { x: 0, y: -1 },
    ];

    let mut direction_index = 0;
    let corner = *corners.iter().next().expect("Corner set is empty!");
    points.insert(Point { x: 0, y: 0 }, corner);

    let mut last = corner;

    // find the first point and also add it to the positions
    let mut current_number = *pairs
        .get(&corner)
        .expect("first corner has no neighbors!")
        .iter()
        .next()
        .expect("First corner has no valid neighbors!");

    let mut current_position = Point { x: 0, y: 0 } + directions[direction_index];
    points.insert(current_position, current_number);

    loop {
        let mut next_options: Vec<i32> = pairs
            .get(&current_number)
            .expect("Cannot find pair for last value!")
            .iter()
            .map(|n| *n)
            .collect();

        next_options = next_options
            .iter()
            .filter(|n| **n != last && (corners.contains(*n) || edges.contains(*n)))
            .map(|n| *n)
            .collect();

        if next_options.len() > 1 {
            panic!("Found more than 1 next option!");
        }

        last = current_number;
        current_number = *next_options.iter().next().expect("Faild to get list");

        let d = directions[direction_index];
        current_position = current_position + d;
        points.insert(current_position, current_number);

        if corners.contains(&current_number) {
            direction_index += 1;
        }

        if current_number == corner {
            println!("finished");
            break;
        }
    }
}

fn fill_inner(
    pairs: &HashMap<i32, HashSet<i32>>,
    corners: &HashSet<i32>,
    edges: &HashSet<i32>,
    points: &mut HashMap<Point<i32>, i32>,
    length: usize,
) {
    // keeps track of all already inserted values
    let mut inserted: HashSet<i32> = HashSet::new();

    for y in 1..(length - 1) {
        for x in 1..(length - 1) {
            let point = Point {
                x: x as i32,
                y: y as i32,
            };

            let above = point + Vector { x: 0, y: -1 };
            let left = point + Vector { x: -1, y: 0 };

            let num_above = points.get(&above).expect("Did not find number above");
            let num_left = points.get(&left).expect("Did not find number left");

            let pairs_above = pairs.get(num_above).expect("Did not find pairs above");
            let pairs_left = pairs.get(num_left).expect("Did not find pairs left");

            let common: Vec<i32> = pairs_above
                .intersection(pairs_left)
                .copied()
                .filter(|m| !corners.contains(m) && !edges.contains(m) && !inserted.contains(m))
                .collect();

            if common.len() > 1 {
                panic!("Found more than one option!");
            }
            let common_number = common
                .into_iter()
                .next()
                .expect("Did not find any maching intersection!");

            points.insert(point, common_number);
            inserted.insert(common_number);
        }
    }
}

// returns all numbers which have `partners` amount of partners
fn find_by_partners(pairs: &HashMap<i32, HashSet<i32>>, partners: usize) -> Vec<i32> {
    let mut corners = Vec::new();
    for m in pairs {
        if (m.1).len() == partners {
            corners.push(*m.0);
        }
    }

    return corners;
}

fn draw(map: &HashMap<Point<i32>, i32>, size: usize) {
    for y in 0..size {
        for x in 0..size {
            let num = *map
                .get(&Point {
                    x: x as i32,
                    y: y as i32,
                })
                .unwrap_or(&0);

            print!("{:>4}", num);
            if x != size - 1 {
                print!("--");
            }
        }
        if y != size - 1 {
            println!("\n{}", "  |   ".repeat(size));
        }
    }
    println!();
}
