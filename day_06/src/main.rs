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

    part1(&pairs, &corners, &edges, length);
    part2(&pairs, &corners, &edges, length);
}

fn part1(
    pairs: &HashMap<i32, HashSet<i32>>,
    corners: &HashSet<i32>,
    edges: &HashSet<i32>,
    length: usize,
) {
    let mut points: HashMap<Point<i32>, i32> = HashMap::new();
    let mut num_lookup: HashMap<i32, Point<i32>> = HashMap::new();

    let corner = *corners.iter().next().expect("Corner set is empty!");
    let first = *pairs
        .get(&corner)
        .expect("first corner has no neighbors!")
        .iter()
        .next()
        .expect("First corner has no valid neighbors!");

    create_frame(
        &pairs,
        &corners,
        &edges,
        &mut points,
        &mut num_lookup,
        corner,
        first,
    );
    fill_inner(
        &pairs,
        &corners,
        &edges,
        &mut points,
        &mut num_lookup,
        length,
    );

    let center = length / 2;
    println!("{}", center);
    // draw(&points, length);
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

fn part2(
    pairs: &HashMap<i32, HashSet<i32>>,
    corners: &HashSet<i32>,
    edges: &HashSet<i32>,
    length: usize,
) {
    let pos1 = Point { x: 47, y: 30 };
    let pos2 = Point { x: 29, y: 59 };
    let pos3 = Point { x: 56, y: 35 };

    let dir2 = pos2 - pos1;
    let dir3 = pos3 - pos1;

    for c in corners {
        let options = pairs.get(c).expect("Did not find options for corner");

        for o in options {
            let mut points: HashMap<Point<i32>, i32> = HashMap::new();
            let mut num_lookup: HashMap<i32, Point<i32>> = HashMap::new();

            create_frame(
                &pairs,
                &corners,
                &edges,
                &mut points,
                &mut num_lookup,
                *c,
                *o,
            );
            fill_inner(
                &pairs,
                &corners,
                &edges,
                &mut points,
                &mut num_lookup,
                length,
            );

            if points.len() != num_lookup.len() {
                panic!("Miss match in point lookup count!");
            }

            // where are 1, 2 and 3 inside the frame?
            let pos1_frame = *num_lookup.get(&1).expect("Position for 1 should exist");
            let pos2_frame = *num_lookup.get(&2).expect("Position for 2 should exist");
            let pos3_frame = *num_lookup.get(&3).expect("Position for 3 should exist");

            // where should be 2 and 3 if the frame is correct?
            let pos2_calc = pos1_frame + dir2;
            let pos3_calc = pos1_frame + dir3;

            // check if 2 and 3 actually match.
            if pos2_frame == pos2_calc && pos3_frame == pos3_calc {
                println!("Found solution for 2");

                let offset = pos1 - pos1_frame;
                let p2026 = num_lookup
                    .get(&2026)
                    .expect("There should be a position for 2026");
                let result = *p2026 + offset;

                println!("Pos 1: {:?}", pos1_frame + offset);

                println!("Result {},{}", result.x, result.y);

                return;
            }
        }
    }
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
    num_lookup: &mut HashMap<i32, Point<i32>>,
    corner: i32,
    first: i32,
) {
    let directions = vec![
        Vector { x: 1, y: 0 },
        Vector { x: 0, y: 1 },
        Vector { x: -1, y: 0 },
        Vector { x: 0, y: -1 },
    ];

    let mut direction_index = 0;
    insert(points, num_lookup, corner, Point { x: 0, y: 0 });

    let mut last = corner;

    // find the first point and also add it to the positions
    let mut current_number = first;

    let mut current_position = Point { x: 0, y: 0 } + directions[direction_index];
    insert(points, num_lookup, current_number, current_position);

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
        insert(points, num_lookup, current_number, current_position);

        if corners.contains(&current_number) {
            direction_index += 1;
        }

        if current_number == corner {
            break;
        }
    }
}

fn fill_inner(
    pairs: &HashMap<i32, HashSet<i32>>,
    corners: &HashSet<i32>,
    edges: &HashSet<i32>,
    points: &mut HashMap<Point<i32>, i32>,
    num_lookup: &mut HashMap<i32, Point<i32>>,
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

            insert(points, num_lookup, common_number, point);
            inserted.insert(common_number);
        }
    }
}

fn insert(
    points: &mut HashMap<Point<i32>, i32>,
    num_lookup: &mut HashMap<i32, Point<i32>>,
    number: i32,
    position: Point<i32>,
) {
    points.insert(position, number);
    num_lookup.insert(number, position);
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
