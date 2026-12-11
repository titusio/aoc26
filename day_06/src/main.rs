use std::{
    collections::{HashMap, HashSet},
    num, vec,
};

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
    let corners = find_by_partners(&pairs, 2);
    let edges = find_by_partners(&pairs, 3);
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
