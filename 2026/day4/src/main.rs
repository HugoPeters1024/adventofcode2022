use std::{cmp::Reverse, collections::{BinaryHeap, VecDeque}, io::BufRead};

fn partial_fit_with_gap(code: &[char], instr: &VecDeque<char>, gap: usize) -> bool {
    let mut needle = 0;
    loop {
        for c in instr {
            if needle >= code.len() {
                return true;
            }
            if code[needle] != *c && code[needle] != '?' {
                return false;
            }
            needle += 1
        }
        needle += gap
    }
}

pub fn best_potential_fit(code: &[char], instr: &VecDeque<char>) -> Option<usize> {
    for gap in 0..code.len() {
        if partial_fit_with_gap(code, instr, gap) {
            return Some(gap);
        }
    }

    None
}

const ALL_CHARS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn search(code: &[char]) -> usize {
    let mut work: BinaryHeap<(Reverse<usize>, VecDeque<char>)> = BinaryHeap::new();

    work.push((Reverse(code.len()), VecDeque::new()));

    while let Some((Reverse(best_gap), instr)) = work.pop() {
        if best_gap == 0 {
            return instr.len();
        }

        for c in ALL_CHARS {
            let mut instr = instr.clone();
            instr.push_back(c);
            if let Some(gap) = best_potential_fit(code, &instr) {
                work.push((Reverse(gap), instr));
            }
        }
    }

    panic!()
}

fn main() {
    let codes: Vec<Vec<char>> = std::io::stdin()
        .lock()
        .lines()
        .map(|x| x.unwrap().chars().collect())
        .collect();

    let mut sum = 0;
    for code in codes.iter() {
        dbg!(search(code));
        sum += search(code);
    }

    println!("Part 1: {sum}");

    let long = codes.concat();

    let sum = search(&long);
    println!("Part 2: {}", sum);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    pub fn test() {
        assert_eq!(best_potential_fit(&['b', 'a', 'b'], &VecDeque::from_iter(['b'])), Some(1));
        assert_eq!(best_potential_fit(&['b', 'a', 'b'], &VecDeque::from_iter(['a'])), None);
    }
}
