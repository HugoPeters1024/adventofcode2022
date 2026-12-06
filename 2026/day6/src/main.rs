use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::BufRead;

use nom::Parser;
use nom::bytes::complete::tag;
use nom::character::complete::{multispace0, usize};
use nom::multi::{separated_list0, separated_list1};
use z3::Solver;
use z3::ast::Int;

fn parse_connection(inp: &str) -> nom::IResult<&str, (usize, Vec<usize>)> {
    (usize, tag("-"), separated_list1(tag(","), usize))
        .map(|(x, _, xs)| (x, xs))
        .parse(inp)
}

fn shortest_distance_from_to(
    conns: &HashMap<usize, HashSet<usize>>,
    start: usize,
    target: usize,
) -> usize {
    let mut work: BinaryHeap<(Reverse<usize>, usize)> = BinaryHeap::new();
    let mut visisted: HashSet<usize> = HashSet::new();
    work.push((Reverse(0), start));

    while let Some((Reverse(dist), current)) = work.pop() {
        if !visisted.insert(current) {
            continue;
        }

        if current == target {
            return dist;
        }

        for next_hop in conns[&current].iter() {
            work.push((Reverse(dist + 1), *next_hop));
        }
    }

    panic!("no route")
}

fn abs(x: &Int) -> Int {
    x.ge(0).ite(x, &(-x))
}

fn main() {
    let mut conns: HashMap<usize, HashSet<usize>> = HashMap::new();

    for (lhs, xs) in std::io::stdin()
        .lock()
        .lines()
        .map(|x| parse_connection(&x.unwrap()).unwrap().1)
    {
        conns.entry(lhs).or_default().extend(&xs);
        for x in xs {
            conns.entry(x).or_default().insert(lhs);
        }
    }

    let mut distance_to_edge: HashMap<usize, usize> = HashMap::new();

    for start in conns.keys() {
        let mut work: BinaryHeap<(Reverse<usize>, usize)> = BinaryHeap::new();
        let mut visisted: HashSet<usize> = HashSet::new();
        work.push((Reverse(0), *start));

        while let Some((Reverse(dist), current)) = work.pop() {
            if !visisted.insert(current) {
                continue;
            }
            if conns[&current].len() < 4 {
                distance_to_edge.insert(*start, dist);
                break;
            }

            for next_hop in conns[&current].iter() {
                work.push((Reverse(dist + 1), *next_hop));
            }
        }
    }

    let furthest = distance_to_edge.iter().max_by_key(|x| x.1).unwrap().0;
    println!("Part 1: {}", furthest);

    let solver = Solver::new();
    let horz = (&Int::fresh_const("horz_x"), &Int::fresh_const("horz_y"));
    let vert = (horz.1, &-horz.0);

    solver.assert(horz.0.ge(0));
    solver.assert(horz.1.ge(0));

    let (x1, y1) = (&Int::from_i64(47), &Int::from_i64(30));
    let (x2, y2) = (&Int::from_i64(29), &Int::from_i64(59));
    let (x3, y3) = (&Int::from_i64(56), &Int::from_i64(35));

    let p1p2 = shortest_distance_from_to(&conns, 1, 2);
    let p1p2_a = &Int::fresh_const("p1p2_a");
    let p1p2_b = &Int::fresh_const("p1p2_b");
    solver.assert((abs(p1p2_a) + abs(p1p2_b)).eq(Int::from_i64(p1p2 as i64)));
    solver.assert((p1p2_a * horz.0 + p1p2_b * vert.0).eq(x2 - x1));
    solver.assert((p1p2_a * horz.1 + p1p2_b * vert.1).eq(y2 - y1));

    let p2p3 = shortest_distance_from_to(&conns, 2, 3);
    let p2p3_a = &Int::fresh_const("p2p3_a");
    let p2p3_b = &Int::fresh_const("p2p3_b");
    solver.assert((abs(p2p3_a) + abs(p2p3_b)).eq(Int::from_i64(p2p3 as i64)));
    solver.assert((p2p3_a * horz.0 + p2p3_b * vert.0).eq(x3 - x2));
    solver.assert((p2p3_a * horz.1 + p2p3_b * vert.1).eq(y3 - y2));

    let p3p1 = shortest_distance_from_to(&conns, 3, 1);
    let p3p1_a = &Int::fresh_const("p3p1_a");
    let p3p1_b = &Int::fresh_const("p3p1_b");
    solver.assert((abs(p3p1_a) + abs(p3p1_b)).eq(Int::from_i64(p3p1 as i64)));
    solver.assert((p3p1_a * horz.0 + p3p1_b * vert.0).eq(x1 - x3));
    solver.assert((p3p1_a * horz.1 + p3p1_b * vert.1).eq(y1 - y3));

    let corners: Vec<usize> = conns
        .clone()
        .into_iter()
        .filter_map(|(idx, xs)| if xs.len() == 2 { Some(idx) } else { None })
        .collect();

    let ca = corners[0];
    let cb = corners[1..]
        .iter()
        .filter(|b| shortest_distance_from_to(&conns, ca, **b) == 40)
        .next()
        .unwrap();

    let (x7, y7) = (&Int::fresh_const("p7x"), &Int::fresh_const("p7y"));

    const PT7: usize = 2026;

    let p1p7 = shortest_distance_from_to(&conns, 1, PT7);
    let p1p7_a = &Int::fresh_const("p1p7_a");
    let p1p7_b = &Int::fresh_const("p1p7_b");
    solver.assert((abs(p1p7_a) + abs(p1p7_b)).eq(Int::from_i64(p1p7 as i64)));
    solver.assert((p1p7_a * horz.0 + p1p7_b * vert.0).eq(x7 - x1));
    solver.assert((p1p7_a * horz.1 + p1p7_b * vert.1).eq(y7 - y1));

    let p2p7 = shortest_distance_from_to(&conns, 2, PT7);
    let p2p7_a = &Int::fresh_const("p2p7_a");
    let p2p7_b = &Int::fresh_const("p2p7_b");
    solver.assert((abs(p2p7_a) + abs(p2p7_b)).eq(Int::from_i64(p2p7 as i64)));
    solver.assert((p2p7_a * horz.0 + p2p7_b * vert.0).eq(x7 - x2));
    solver.assert((p2p7_a * horz.1 + p2p7_b * vert.1).eq(y7 - y2));

    let p3p7 = shortest_distance_from_to(&conns, 3, PT7);
    let p3p7_a = &Int::fresh_const("p3p7_a");
    let p3p7_b = &Int::fresh_const("p3p7_b");
    solver.assert((abs(p3p7_a) + abs(p3p7_b)).eq(Int::from_i64(p3p7 as i64)));
    solver.assert((p3p7_a * horz.0 + p3p7_b * vert.0).eq(x7 - x3));
    solver.assert((p3p7_a * horz.1 + p3p7_b * vert.1).eq(y7 - y3));

    let (ca_x, ca_y) = (&Int::fresh_const("ca_x"), &Int::fresh_const("ca_y"));
    let cap7 = shortest_distance_from_to(&conns, ca, PT7);
    let cap7_a = &Int::fresh_const("cap7_a");
    let cap7_b = &Int::fresh_const("cap7_b");
    solver.assert((abs(cap7_a) + abs(cap7_b)).eq(Int::from_i64(cap7 as i64)));
    solver.assert((cap7_a * horz.0 + cap7_b * vert.0).eq(x7 - ca_x));
    solver.assert((cap7_a * horz.1 + cap7_b * vert.1).eq(y7 - ca_y));

    let (cb_x, cb_y) = (&Int::fresh_const("cb_x"), &Int::fresh_const("cb_y"));
    let p7cb = shortest_distance_from_to(&conns, PT7, *cb);
    let p7cb_a = &Int::fresh_const("p7cb_a");
    let p7cb_b = &Int::fresh_const("p7cb_b");
    solver.assert((abs(p7cb_a) + abs(p7cb_b)).eq(Int::from_i64(p7cb as i64)));
    solver.assert((p7cb_a * horz.0 + p7cb_b * vert.0).eq(x7 - cb_x));
    solver.assert((p7cb_a * horz.1 + p7cb_b * vert.1).eq(y7 - cb_y));

    // Also constrain the corners to known points so that they are constraint by
    // the known values. This removes any ambiguity in the solution.
    let cap1 = shortest_distance_from_to(&conns, ca, 1);
    let cap1_a = &Int::fresh_const("cap1_a");
    let cap1_b = &Int::fresh_const("cap1_b");
    solver.assert((abs(cap1_a) + abs(cap1_b)).eq(Int::from_i64(cap1 as i64)));
    solver.assert((cap1_a * horz.0 + cap1_b * vert.0).eq(x1 - ca_x));
    solver.assert((cap1_a * horz.1 + cap1_b * vert.1).eq(y1 - ca_y));

    let cap2 = shortest_distance_from_to(&conns, ca, 2);
    let cap2_a = &Int::fresh_const("cap2_a");
    let cap2_b = &Int::fresh_const("cap2_b");
    solver.assert((abs(cap2_a) + abs(cap2_b)).eq(Int::from_i64(cap2 as i64)));
    solver.assert((cap2_a * horz.0 + cap2_b * vert.0).eq(x2 - ca_x));
    solver.assert((cap2_a * horz.1 + cap2_b * vert.1).eq(y2 - ca_y));

    let cap3 = shortest_distance_from_to(&conns, ca, 3);
    let cap3_a = &Int::fresh_const("cap3_a");
    let cap3_b = &Int::fresh_const("cap3_b");
    solver.assert((abs(cap3_a) + abs(cap3_b)).eq(Int::from_i64(cap3 as i64)));
    solver.assert((cap3_a * horz.0 + cap3_b * vert.0).eq(x3 - ca_x));
    solver.assert((cap3_a * horz.1 + cap3_b * vert.1).eq(y3 - ca_y));

    for [x7, y7] in solver.solutions([x7, y7], false) {
        println!("Part 2: {},{}", x7, y7);
    }
}
