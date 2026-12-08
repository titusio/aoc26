fn main() {
    let code = String::from("bbbbbbbb");

    let options = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    for i in 0..code.len() {
        let mut instruction = String::new();

        for j in 0..i {
            instruction.push('?');
            for o in options.iter() {
                let t =
                let m = matches(&String::from(*o), &code);
            }
        }
    }
}

fn matches(instructions: &String, target: &String) -> bool {
    let target_length = target.len();

    let targ: Vec<char> = target.chars().collect();
    let ins: Vec<char> = instructions.chars().collect();

    let mut t = 0;

    for i in 0..target_length {
        if targ[i] == ins[t] || targ[i] == '?' {
            t += 1;
            t %= instructions.len();
            continue;
        }

        return false;
    }

    return true;
}
