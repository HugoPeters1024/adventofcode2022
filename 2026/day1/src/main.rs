use std::{collections::HashMap, io::BufRead};

fn main() {
    let mut counts: HashMap<isize, isize> = HashMap::new();
    for line in std::io::stdin().lock().lines().map(Result::unwrap) {
        let v = line.parse::<isize>().unwrap();
        *counts.entry(v).or_default() += 1;
    }

    let mut product: isize = 1;
    let mut counts = counts.iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_, cnt)| { *cnt * -1 });

    for (x,_) in counts.iter().take(3) {
        product *= **x;
    }

    println!("Part 1: {product}");

    let mut product: isize = 1;
    let mut counts = counts.iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_, cnt)| { *cnt });

    for (x,_) in counts.iter().take(3) {
        product *= **x;
    }

    println!("Part 2: {product}");
}
