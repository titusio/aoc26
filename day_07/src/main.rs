use rusttype::{Point, point};

#[derive(Debug)]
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
        offset: Point<i32>,
    },
}

fn main() {
    let input = "
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
        ";

    let instructions = parse_input(input);
    for i in instructions {
        println!("{:?}", i);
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
        offset: point(x, y),
    }
}
