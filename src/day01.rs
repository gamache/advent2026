use std::collections::HashMap;

pub fn run(lines: &Vec<String>) {
    part1(&lines);
    part2(&lines);
}

fn part1(lines: &Vec<String>) {
    let mut map: HashMap<u32, u32> = HashMap::new();
    for line in lines {
        let val = line.parse::<u32>().unwrap();
        let count = *map.get(&val).unwrap_or(&0);
        map.insert(val, count + 1);
    }

    let mut sorted: Vec<_> = map.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let answer = sorted[0].0 * sorted[1].0 * sorted[2].0;
    println!("part 1: {}", answer);
}

fn part2(lines: &Vec<String>) {
    let mut map: HashMap<u32, u32> = HashMap::new();
    for line in lines {
        let val = line.parse::<u32>().unwrap();
        let count = *map.get(&val).unwrap_or(&0);
        map.insert(val, count + 1);
    }

    let mut sorted: Vec<_> = map.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    let answer = sorted[0].0 * sorted[1].0 * sorted[2].0;
    println!("part 2: {}", answer);
}
