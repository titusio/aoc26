use std::{
    collections::{HashMap, HashSet},
    num, vec,
};

use rusttype::Point;

fn main() {
    let input = "
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
        ";

    let pairs = parse_input(input);
    let corners: HashSet<i32> = find_by_partners(&pairs, 2).into_iter().collect();
    let edges: HashSet<i32> = find_by_partners(&pairs, 3).into_iter().collect();

    let mut points: HashMap<Point<i32>, Option<i32>> = HashMap::new();

    let corner = *corners.iter().next().expect("Corner set is empty!");
    points.insert(Point { x: 0, y: 0 }, Some(corner));
    let mut last = corner;
    let mut current_number = *pairs
        .get(&corner)
        .expect("first corner has no neighbors!")
        .iter()
        .next()
        .expect("First corner has no valid neighbors!");

    loop {
        println!("Current number: {}", current_number);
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

        // println!(
        //     "current number: {} | next_options {:?}",
        //     current_number, next_options
        // );
        // println!("next options: {}", next_options.len());

        if next_options.len() > 1 {
            panic!("Found more than 1 next option!");
        }

        last = current_number;
        current_number = *next_options.iter().next().expect("Faild to get list");

        if current_number == corner {
            println!("finished");
            break;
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
