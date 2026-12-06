use std::{
    collections::{HashSet, VecDeque},
    io::BufRead,
};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::usize,
    sequence::{delimited, preceded},
};

#[derive(Debug)]
enum Action {
    Append(usize),
    Multiply(usize),
    Div(usize),
    Replace(usize, usize),
    ToOctal,
    PopRight,
}

impl Action {
    fn apply(&self, inp: usize) -> usize {
        let next = match self {
            Action::Append(x) => inp * 10 + x,
            Action::Multiply(x) => inp * x,
            Action::Div(x) => inp / x,
            Action::Replace(x, y) => map_digits(inp, |i| if i == *x { *y } else { i }),
            Action::ToOctal => to_octal(inp),
            Action::PopRight => inp / 10,
        };

        if next > 9999 { inp } else { next }
    }
}

fn to_octal(v: usize) -> usize {
    let mut v = v;
    let mut digits = Vec::new();
    while v > 0 {
        digits.push(v % 8);
        v = v / 8;
    }

    digits.reverse();
    digits.iter().fold(0, |acc, x| (acc * 10) + x)
}

fn map_digits<T: Fn(usize) -> usize>(v: usize, f: T) -> usize {
    let mut v = v;
    let mut digits = Vec::new();
    while v >= 10 {
        digits.push(v % 10);
        v = v / 10;
    }
    digits.push(v);

    digits.reverse();
    digits.iter().fold(0, |acc, x| (acc * 10) + f(*x))
}

fn parse_action(input: &str) -> IResult<&str, Action> {
    delimited(
        tag("["),
        alt((
            preceded(tag("*"), usize).map(Action::Multiply),
            preceded(tag("/"), usize).map(Action::Div),
            (usize, tag("->"), usize).map(|(lhs, _, rhs)| Action::Replace(lhs, rhs)),
            tag("oct").map(|_| Action::ToOctal),
            tag("bksp").map(|_| Action::PopRight),
            usize.map(Action::Append),
        )),
        tag("]"),
    )
    .parse(input)
}

fn main() {
    let actions: Vec<Action> = std::io::stdin()
        .lock()
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .split_whitespace()
        .map(parse_action)
        .map(|x| x.unwrap().1)
        .collect();

    let mut visited: HashSet<usize> = HashSet::new();
    let mut work: VecDeque<(usize, usize)> = VecDeque::new();

    work.push_front((0, 0));

    while let Some((depth, v)) = work.pop_front() {
        if depth > 3 {
            continue;
        }
        visited.insert(v);

        for action in actions.iter() {
            work.push_front((depth + 1, action.apply(v)));
        }
    }

    dbg!(&visited);
    let sum = visited.iter().sum::<usize>();
    println!("Part 1: {sum}");

    let mut visited: HashSet<usize> = HashSet::new();
    let mut work: VecDeque<usize> = VecDeque::new();

    work.push_front(0);

    while let Some(v) = work.pop_front() {
        if !visited.insert(v) {
            continue;
        }

        for action in actions.iter() {
            work.push_front(action.apply(v));
        }
    }

    let sum = visited.iter().sum::<usize>();
    println!("Part 2: {sum}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test() {
        assert_eq!(to_octal(108), 154);
        assert_eq!(map_digits(2102, |x| if x == 2 { 5 } else { x }), 5105);
        assert_eq!(map_digits(0, |x| if x == 0 { 7 } else { x }), 7);
    }
}
