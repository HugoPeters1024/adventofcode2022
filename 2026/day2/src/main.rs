use std::{collections::HashMap, io::BufRead};

fn main() {
    let program: Vec<char> = std::io::stdin()
        .lock()
        .lines()
        .into_iter()
        .next()
        .unwrap()
        .unwrap()
        .chars()
        .collect::<Vec<_>>();

    let env = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut distance = 0;
    let mut needle = 0;
    for instr in &program {
        let mut travelled = 0;
        while *instr != env[needle] || travelled == 0 {
            needle = (needle + 1) % env.len();
            travelled += 1;
        }
        distance += travelled;
    }

    println!("Part 1: {distance}");

    let mut distance = 0;
    let mut needle = 0;
    let mut counts: HashMap<char, usize> = HashMap::new();
    for instr in &program {
        *counts.entry(*instr).or_default() += 1;
    }

    while !counts.is_empty() {
        let mut cand_needle = needle;
        let mut about_to_travel = env.len();
        while !counts.contains_key(&env[cand_needle]) {
            cand_needle = if cand_needle == 0 {
                env.len() - 1
            } else {
                cand_needle - 1
            };
            about_to_travel -= 1;
        }

        *counts.get_mut(&env[cand_needle]).unwrap() -= 1;

        if *counts.get(&env[cand_needle]).unwrap() == 0 {
            counts.remove(&env[cand_needle]);
        }
        distance += about_to_travel;
        needle = (needle + about_to_travel) % env.len();
    }

    println!("Part 2: {distance}");
}
