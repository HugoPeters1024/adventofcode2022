use std::collections::{HashMap, HashSet};

use z3::{
    Solver,
    ast::{Bool, Int},
};

#[derive(Clone)]
enum Condition {
    LT(i64),
    GT(i64),
}

#[derive(Clone)]
enum Instr {
    RegPlusX(i64),
    XMinusReg(i64),
}

#[derive(Clone)]
struct Range(i64, i64);

enum SplitResult {
    AllTrue(Range),
    AllFalse(Range),
    TrueAndFalse(Range, Range),
}

impl Range {
    pub fn is_empty(&self) -> bool {
        self.0 >= self.1
    }
    pub fn shifted(&self, x: i64) -> Self {
        Range(self.0 + x, self.1 + x)
    }

    pub fn split_gt(&self, x: i64) -> SplitResult {
        let boundary = x.saturating_add(1);
        if self.1 <= boundary {
            SplitResult::AllFalse(self.clone())
        } else if self.0 > x {
            SplitResult::AllTrue(self.clone())
        } else {
            SplitResult::TrueAndFalse(Range(boundary, self.1), Range(self.0, boundary))
        }
    }

    pub fn split_lt(&self, x: i64) -> SplitResult {
        if self.1 <= x {
            SplitResult::AllTrue(self.clone())
        } else if self.0 >= x {
            SplitResult::AllFalse(self.clone())
        } else {
            SplitResult::TrueAndFalse(Range(self.0, x), Range(x, self.1))
        }
    }

    pub fn xminusrange(&self, x: i64) -> Self {
        let reflect = |bound: i64| (i128::from(x) - i128::from(bound) + 1).try_into().unwrap();
        Self(reflect(self.1), reflect(self.0))
    }

    pub fn contains(&self, x: i64) -> bool {
        self.0 <= x && x < self.1
    }

    pub fn apply(&self, instr: &Instr) -> Self {
        match instr {
            Instr::RegPlusX(x) => self.shifted(*x),
            Instr::XMinusReg(x) => self.xminusrange(*x),
        }
    }
}

fn main() {
    let instrs: Vec<(Instr, Option<Condition>)> = std::io::stdin()
        .lines()
        .map(|l| l.unwrap())
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (line, cond) = l.split_once(" if ").unwrap_or((&l, ""));
            let instr = if let Some(x) = sscanf::sscanf!(line, "acc = acc + {i64}") {
                Instr::RegPlusX(x)
            } else if let Some(x) = sscanf::sscanf!(line, "acc = {i64} - acc") {
                Instr::XMinusReg(x)
            } else {
                panic!("{}", l)
            };

            let condition = if let Some((op, v)) = sscanf::sscanf!(cond, "acc {char} {i64}") {
                match op {
                    '>' => Some(Condition::GT(v)),
                    '<' => Some(Condition::LT(v)),
                    _ => None,
                }
            } else {
                None
            };
            (instr, condition)
        })
        .collect();

    let mut acc = 2026;
    for (instr, cond) in instrs.iter() {
        match cond {
            Some(Condition::LT(x)) => {
                if !(acc < *x) {
                    continue;
                }
            }
            Some(Condition::GT(x)) => {
                if !(acc > *x) {
                    continue;
                }
            }
            None => (),
        }
        match instr {
            Instr::RegPlusX(x) => acc = acc + x,
            Instr::XMinusReg(x) => acc = x - acc,
        }
    }

    println!("Part 1: {}", acc);

    let mut reverse_instrs = instrs.clone();
    reverse_instrs.reverse();
    //let solution = solutions_for(&reverse_instrs, 0, 2026);

    //println!("Part 2: {}", solution);

    let range = Range(i64::MIN / 2, i64::MAX / 2 + 1);
    let mut range_acc = Vec::new();
    ranges_at_end(&instrs[0..instrs.len() / 2], 0, range, &mut range_acc);

    dbg!(range_acc.len());

    let mut numbers_acc = Vec::new();
    valid_numbers_at(&reverse_instrs[0..instrs.len() - instrs.len()/2], 0, 2026, &mut numbers_acc);

    dbg!(numbers_acc.len());

    let mut ranges_sorted_lhs = range_acc.clone();
    ranges_sorted_lhs.sort_by_key(|x| x.0);

    let mut ranges_sorted_rhs = range_acc.clone();
    ranges_sorted_rhs.sort_by_key(|x| x.1);

    let mut sum = 0;
    let mut count = 0;
    for number in numbers_acc.iter() {
        let matches_lhs = ranges_sorted_lhs.partition_point(|r| r.0 <= *number);
        let matches_rhs = ranges_sorted_rhs.partition_point(|r| r.1 <= *number);

        sum += matches_lhs - matches_rhs;
        count += 1;
        if count % 1000000 == 0 {
            println!("{}/{}", count, numbers_acc.len());
        }
    }

    println!("Part 2: {}", sum);

    //let solver = Solver::new();
    //let initial_acc = Int::fresh_const("acc");
    //let mut acc = initial_acc.clone();
    //for (instr, cond) in instrs.iter() {
    //    let next_acc = match instr {
    //        Instr::RegPlusX(x) => &acc + Int::from_i64(*x),
    //        Instr::XMinusReg(x) => Int::from_i64(*x) - &acc,
    //    };

    //    let cond = match cond {
    //        Some(Condition::GT(x)) => acc.gt(Int::from_i64(*x)),
    //        Some(Condition::LT(x)) => acc.lt(Int::from_i64(*x)),
    //        None => Bool::from_bool(true),
    //    };

    //    acc = cond.ite(&next_acc, &acc);
    //}
    //solver.assert(acc.eq(2026));

    //let mut sum = 0;
    //let mut min = i64::MIN;
    //let mut max = i64::MAX;
    //for solution in solver.solutions(initial_acc, false) {
    //    sum += 1;
    //    min = min.max(solution.as_i64().unwrap());
    //    max = max.min(solution.as_i64().unwrap());
    //    if sum % 100 == 0 {
    //        println!("found {} solutions so far... min {}, max {}", sum, min, max);
    //    }
    //}
    //println!("Part 2: {}", sum);
}

fn valid_numbers_at(
    reverse_instr: &[(Instr, Option<Condition>)],
    depth: usize,
    target: i64,
    acc: &mut Vec<i64>,
) -> usize {
    if depth >= reverse_instr.len() {
        acc.push(target);
        return 1;
    }

    let (instr, cond) = &reverse_instr[depth];
    let new_target = match instr {
        Instr::RegPlusX(x) => target - x,
        Instr::XMinusReg(x) => x - target,
    };

    let solution = match cond {
        Some(Condition::LT(x)) => {
            (if new_target < *x {
                valid_numbers_at(reverse_instr, depth + 1, new_target, acc)
            } else {
                0
            }) + if target >= *x {
                valid_numbers_at(&reverse_instr, depth + 1, target, acc)
            } else {
                0
            }
        }
        Some(Condition::GT(x)) => {
            (if new_target > *x {
                valid_numbers_at(&reverse_instr, depth + 1, new_target, acc)
            } else {
                0
            }) + if target <= *x {
                valid_numbers_at(&reverse_instr, depth + 1, target, acc)
            } else {
                0
            }
        }
        None => valid_numbers_at(&reverse_instr, depth + 1, new_target, acc),
    };

    solution
}

fn ranges_at_end(
    instrs: &[(Instr, Option<Condition>)],
    depth: usize,
    range: Range,
    acc: &mut Vec<Range>,
) {
    if depth >= instrs.len() {
        acc.push(range);
        return;
    }

    let (instr, cond) = &instrs[depth];

    match cond {
        Some(condition) => {
            let split_result = match condition {
                Condition::LT(x) => range.split_lt(*x),
                Condition::GT(x) => range.split_gt(*x),
            };

            match split_result {
                SplitResult::AllTrue(range) => {
                    ranges_at_end(instrs, depth + 1, range.apply(instr), acc);
                }
                SplitResult::AllFalse(range) => {
                    ranges_at_end(instrs, depth + 1, range, acc);
                }
                SplitResult::TrueAndFalse(yes, no) => {
                    ranges_at_end(instrs, depth + 1, yes.apply(instr), acc);
                    ranges_at_end(instrs, depth + 1, no, acc);
                }
            }
        }
        None => ranges_at_end(instrs, depth + 1, range.apply(instr), acc),
    }
}
