use std::collections::HashMap;

pub fn run(program: String) {
    part1(&program);
    part2(&program);
}

fn part1(program: &str) {
    let mut from = 'r';
    let mut d = 0usize;
    for c in program.trim().chars() {
        d += distance(from, c);
        from = c;
    }
    println!("day 2 part 1: {}", d)
}

fn part2(program: &str) {
    let mut instructions: HashMap<char, usize> = HashMap::new();
    for c in program.trim().chars() {
        let count = *instructions.get(&c).unwrap_or(&0);
        instructions.insert(c, count + 1);
    }

    let mut from = 'r';
    let mut d = 0;

    while instructions.len() > 0 {
        let mut nexts: Vec<&char> = instructions.keys().collect();
        nexts.sort_by(|&a, &b| distance(from, *b).cmp(&distance(from, *a)));
        let next = *nexts[0];
        let count = *instructions.get(&next).unwrap();
        if count > 1 {
            instructions.insert(next, count - 1);
        } else {
            instructions.remove(&next);
        }
        d += distance(from, next);
        from = next;
    }
    println!("day 2 part 2: {}", d);
}

const RAINBOW: &str = "roygbv";

fn distance(from: char, to: char) -> usize {
    let from_index = RAINBOW.find(from).unwrap();
    let to_index = RAINBOW.find(to).unwrap();
    let d = (RAINBOW.len() + to_index - from_index) % RAINBOW.len();
    if d == 0 { RAINBOW.len() } else { d }
}
