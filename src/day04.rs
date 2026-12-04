pub fn run(lines: &Vec<String>) {
    let inst_count: usize = lines
        .iter()
        .map(|barcode| shortest_instruction(barcode).len())
        .sum();
    println!("day 4 part 1: {}", inst_count);

    let part2_barcode = lines.join("");
    println!(
        "day 4 part 2: {}",
        shortest_instruction(&part2_barcode).len()
    );
}

fn shortest_instruction(barcode: &str) -> String {
    for len in 1..(barcode.len() + 1) {
        if let Some(inst) = instruction(barcode, len) {
            return inst;
        }
    }
    panic!("should not get here")
}

fn instruction(barcode: &str, len: usize) -> Option<String> {
    let chars: Vec<char> = barcode.chars().collect();
    let chunks = chars.chunks(len).into_iter();

    let mut inst: Vec<char> = vec![];

    'chunks: for chunk in chunks {
        if inst.len() == 0 {
            inst = chunk.into();
            continue;
        }

        let pattern: Vec<char> = chunk.into();

        'compare: for i in 0..inst.len() {
            if pattern.len() < i + 1 {
                break 'chunks;
            }

            if pattern[i] == '?' {
                continue 'compare;
            }

            if inst[i] == '?' {
                inst[i] = pattern[i]
            } else if inst[i] != pattern[i] {
                return None;
            }
        }
    }

    Some(inst.into_iter().collect())
}
