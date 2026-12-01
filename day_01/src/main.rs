use std::{collections::HashMap, fs};

fn main() {
    let content =
        fs::read_to_string("src/data.txt").expect("Something went wrong reading the file");

    let lines = content.split("\n").collect::<Vec<&str>>();

    let mut numbers = HashMap::new();

    for l in lines {
        if l.is_empty() {
            continue;
        }
        let num: u128 = l.parse().unwrap();
        numbers.entry(num).and_modify(|n| *n += 1).or_insert(1);
    }

    let mut hash_vec: Vec<(&u128, &u128)> = numbers.iter().collect();
    hash_vec.sort_by(|a, b| b.1.cmp(a.1));

    let mut result = 1;
    for i in 0..3 {
        let n = hash_vec.get(i).unwrap().0;
        println!("{}", n);
        result *= n;
    }
    println!("Result: {}", result);
}
