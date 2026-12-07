use std::{collections::HashMap, io::BufRead};

use z3::{
    Solver,
    ast::{Int, Real},
};

fn get_var<'a>(vars: &mut HashMap<&'a str, (Real, Real)>, name: &'a str) -> (Real, Real) {
    if let Some(res) = vars.get(&name) {
        return res.clone();
    } else {
        vars.insert(name, (Real::fresh_const(name), Real::fresh_const(name)));
        get_var(vars, name)
    }
}

fn main() {
    let solver = Solver::new();

    let mut vars: HashMap<&str, (Real, Real)> = HashMap::new();
    let lines: Vec<String> = std::io::stdin()
        .lock()
        .lines()
        .map(|x| x.unwrap())
        .collect();

    for line in lines.iter() {
        let varname = line.split_whitespace().next().unwrap();
        vars.insert(
            varname,
            (Real::fresh_const(varname), Real::fresh_const(varname)),
        );
    }
    for line in lines.iter() {
        if let Some((name, x, y, from)) = sscanf::sscanf!(line, "{str} is {i64},{i64} from {str}") {
            let (name_x, name_y) = get_var(&mut vars, name);
            let (from_x, from_y) = get_var(&mut vars, from);
            solver.assert((from_x + Real::from_int(&Int::from_i64(x))).eq(name_x));
            solver.assert((from_y + Real::from_int(&Int::from_i64(y))).eq(name_y));
        } else if let Some((name, x, y)) = sscanf::sscanf!(line, "{str} is at {i64},{i64}") {
            let (name_x, name_y) = vars.get(name).unwrap();
            solver.assert(Real::from_int(&Int::from_i64(x)).eq(name_x));
            solver.assert(Real::from_int(&Int::from_i64(y)).eq(name_y));
        } else if let Some((name, lhs, rhs)) =
            sscanf::sscanf!(line, "{str} is between {str} and {str}")
        {
            let (name_x, name_y) = get_var(&mut vars, name);
            let (lhs_x, lhs_y) = get_var(&mut vars, lhs);
            let (rhs_x, rhs_y) = get_var(&mut vars, rhs);
            solver.assert((lhs_x + rhs_x).eq(name_x * Real::from_rational(2, 1)));
            solver.assert((lhs_y + rhs_y).eq(name_y * Real::from_rational(2, 1)));
        } else {
            panic!("unparseable: {}", line);
        }
    }

    for (x, y) in solver.solutions(get_var(&mut vars, "SHOVEL"), false) {
        println!("Part 1: SHOVEL is at {},{}", x.as_rational().unwrap().0, y.as_rational().unwrap().0);
    }

    for (x, y) in solver.solutions(get_var(&mut vars, "X"), false) {
        println!("Part 2: X is at {},{}", x.as_rational().unwrap().0, y.as_rational().unwrap().0);
    }
}
