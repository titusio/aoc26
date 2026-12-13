use std::{collections::HashMap, fs};

use rusttype::{Point, Vector, point, vector};

#[derive(Debug, Clone)]
enum Instruction {
    At {
        name: String,
        position: Point<i32>,
    },
    Between {
        name: String,
        a: String,
        b: String,
    },
    From {
        name: String,
        reference: String,
        offset: Vector<i32>,
    },
}

fn main() {
    // let input = "
    //     A is at 10606,13707
    //     B is +17,-161 from A
    //     C is -91,+60 from D
    //     E is at 10379,13888
    //     G is +0,-0 from H
    //     SHOVEL is between F and C
    //     F is at 9960,13817
    //     D is between E and B
    //     ";

    let input = fs::read_to_string("./src/data.txt").unwrap();

    let mut points: HashMap<String, Point<i32>> = HashMap::new();

    let mut instructions = parse_input(input.as_str());

    while instructions.len() > 0 && points.get("SHOVEL").is_none() {
        for i in (0..instructions.len()).rev() {
            match &instructions[i] {
                Instruction::At { name, position } => {
                    points.insert(name.clone(), position.clone());
                    instructions.remove(i);
                }
                Instruction::Between { name, a, b } => {
                    let pos_a = points.get(a);
                    let pos_b = points.get(b);

                    if pos_a.is_none() || pos_b.is_none() {
                        continue;
                    }

                    let pos_a = pos_a.unwrap();
                    let pos_b = pos_b.unwrap();

                    let diff_x = (pos_b.x - pos_a.x) / 2;
                    let diff_y = (pos_b.y - pos_a.y) / 2;

                    let x = pos_a.x + diff_x;
                    let y = pos_a.y + diff_y;

                    points.insert(name.clone(), point(x, y));
                    instructions.remove(i);
                }
                Instruction::From {
                    name,
                    reference,
                    offset,
                } => {
                    let ref_pos = points.get(reference);
                    if ref_pos.is_none() {
                        continue;
                    }

                    let ref_pos = ref_pos.unwrap();
                    let pos = *ref_pos + *offset;
                    points.insert(name.clone(), pos);
                    instructions.remove(i);
                }
            }
        }
    }

    let shovel_pos = points.get("SHOVEL");
    match shovel_pos {
        Some(pos) => println!("Found shovel at {},{}", pos.x, pos.y),
        None => panic!("Did not find shovel"),
    }
}

fn parse_input(input: &str) -> Vec<Instruction> {
    let mut parsed_instructions: Vec<Instruction> = Vec::new();

    for l in input.split("\n") {
        let line = l.trim();
        if line.is_empty() {
            continue;
        }

        let description: Vec<&str> = line.split("is").into_iter().collect();
        let subject = description
            .get(0)
            .expect("Did not find subject of description")
            .trim()
            .to_string();

        let instruction = description
            .get(1)
            .expect("Did not find instruction from description")
            .to_string();

        // parse at instruction
        if instruction.contains("at") {
            let i = parse_at(subject, &instruction);
            parsed_instructions.push(i);
        } else if instruction.contains("between") {
            let i = parse_between(subject, &instruction);
            parsed_instructions.push(i);
        } else if instruction.contains("from") {
            let i = parse_from(subject, &instruction);
            parsed_instructions.push(i);
        } else {
            println!("Unkown instruction: {}", line);
        }
    }

    return parsed_instructions;
}

// parses an instruction placing a subject at a specific position
fn parse_at(subject: String, instruction: &String) -> Instruction {
    let replace = instruction.replace("at", "");
    let nums: Vec<&str> = replace.trim().split(",").collect();
    let x: i32 = nums
        .get(0)
        .expect("Did not find first value of point")
        .parse()
        .expect("Failed to parse first value of point");
    let y: i32 = nums
        .get(1)
        .expect("Did not find second value of point")
        .parse()
        .expect("Failed to parse second value of point");

    let at = Instruction::At {
        name: subject,
        position: point(x, y),
    };

    return at;
}

fn parse_between(subject: String, instruction: &String) -> Instruction {
    let replace = instruction.replace("between", "");
    let refs: Vec<&str> = replace.trim().split("and").collect();

    Instruction::Between {
        name: subject,
        a: refs[0].trim().to_string(),
        b: refs[1].trim().to_string(),
    }
}

fn parse_from(subject: String, instruction: &String) -> Instruction {
    let parts: Vec<&str> = instruction.trim().split("from").collect();
    let off_str: Vec<&str> = parts[0].trim().split(",").collect();

    let x = off_str[0]
        .parse()
        .expect("Can't parse x part of offset instruction");
    let y = off_str[1]
        .parse()
        .expect("Can't parse y part of offset instruction");

    Instruction::From {
        name: subject,
        reference: parts[1].trim().to_string(),
        offset: vector(x, y),
    }
}
