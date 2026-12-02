use std::collections::HashMap;

pub fn run(lines: &Vec<String>) {
    let mut map: HashMap<u32, u32> = HashMap::new();
    for line in lines {
        let val = line.parse::<u32>().unwrap();
        let count = *map.get(&val).unwrap_or(&0);
        map.insert(val, count + 1);
    }

    let mut sorted: Vec<_> = map.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let answer1 = sorted[0].0 * sorted[1].0 * sorted[2].0;
    println!("day 1 part 1: {}", answer1);

    let count = sorted.len();
    let answer2 = sorted[count - 1].0 * sorted[count - 2].0 * sorted[count - 3].0;
    println!("day 1 part 2: {}", answer2);
}
