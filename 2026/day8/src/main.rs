use std::{collections::VecDeque, io::BufRead};

fn iterations_needed(seed_len: usize, target: usize) -> (usize, usize) {
    let mut n = seed_len;
    if target < seed_len {
        return (0, seed_len);
    }
    for d in 1.. {
        n += d;
        if n > target {
            return (d, n);
        }
    }

    panic!()
}

fn character_at(seed: &VecDeque<char>, idx: usize) -> char {
    if idx < seed.len() {
        return seed[idx];
    }
    let mut needle = idx;
    loop {
        if needle < seed.len() {
            return seed[needle];
        }
        let (iter, last_size) = iterations_needed(seed.len(), needle);
        //dbg!((iter, last_size));

        let idx_in_iter_group = iter - (last_size - needle);

        needle = (2 * (iter - 1)) - idx_in_iter_group;

        //dbg!((idx, idx_in_iter_group, iter, needle));
        //println!("moved needle to {}", needle);
    }
}

fn main() {
    let lines = std::io::stdin()
        .lock()
        .lines()
        .map(|x| x.unwrap())
        .collect::<Vec<_>>();

    let seed: VecDeque<char> = sscanf::sscanf!(lines[0], "Seed: {&str}")
        .unwrap()
        .chars()
        .collect();

    let start = sscanf::sscanf!(lines[1], "Password start: {usize}").unwrap();
    let length = sscanf::sscanf!(lines[2], "Password length: {usize}").unwrap();

    let mut pw = seed.clone();
    for n in 1.. {
        if pw.len() >= start + length {
            break;
        }

        for i in (n..2 * n).rev() {
            pw.push_back(pw[i - 1]);
        }
    }

    println!(
        "Part 1: {}",
        pw.iter().skip(start - 1).take(length).collect::<String>()
    );

    let start = start + 100000000000000;
    println!(
        "Part 2: {}",
        (start-1..start + length-1)
            .map(|idx| character_at(&seed, idx))
            .collect::<String>()
    );
}
