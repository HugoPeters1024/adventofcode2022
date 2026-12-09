use std::{io::BufRead};

use bitflags::bitflags;

#[derive(PartialEq, Eq, Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn reverse(&self) -> Self {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

bitflags! {
    #[derive(PartialEq, Eq, Clone, Copy)]
    pub struct MoveOptions: u8 {
        const PIPE = 0b00000001;
        const MINUS = 0b00000010;
        const J = 0b00000100;
        const _7 = 0b00001000;
        const L = 0b00010000;
        const F = 0b00100000;
    }
}

fn can_connect_to(grid: &Vec<Vec<char>>, x: isize, y: isize, dir: Dir) -> bool {
    if x < 0 || x >= grid[0].len() as isize || y < 0 || y >= grid.len() as isize {
        return false;
    }

    let y = y as usize;
    let x = x as usize;

    match (grid[y][x], dir) {
        ('F', Dir::Right | Dir::Down) => true,
        ('J', Dir::Left | Dir::Up) => true,
        ('L', Dir::Up | Dir::Right) => true,
        ('7', Dir::Down | Dir::Left) => true,
        ('-', Dir::Left | Dir::Right) => true,
        ('|', Dir::Up | Dir::Down) => true,
        ('.', _) => true,
        _ => false,
    }
}

fn not_connect_to(grid: &Vec<Vec<char>>, x: isize, y: isize, dir: Dir) -> bool {
    if x < 0 || x >= grid[0].len() as isize || y < 0 || y >= grid.len() as isize {
        return true;
    }

    let y = y as usize;
    let x = x as usize;

    match (grid[y][x], dir) {
        ('F', Dir::Right | Dir::Down) => false,
        ('J', Dir::Left | Dir::Up) => false,
        ('L', Dir::Up | Dir::Right) => false,
        ('7', Dir::Down | Dir::Left) => false,
        ('-', Dir::Left | Dir::Right) => false,
        ('|', Dir::Up | Dir::Down) => false,
        ('.', _) => true,
        _ => true,
    }
}

fn time_to_print(grid: &Vec<Vec<char>>) -> usize {
    let mut sum = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let base = match grid[y][x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };

            sum += base * (1 + y + x * 1000)
        }
    }
    sum
}

fn is_dot(grid: &Vec<Vec<char>>, x: isize, y: isize) -> bool {
    if x < 0 || x >= grid[0].len() as isize || y < 0 || y >= grid.len() as isize {
        return false;
    }
    return grid[y as usize][x as usize] == '.';
}

fn solve(grid: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut grid = grid.clone();

    'outer: loop {
        for y in 0..grid.len() as isize {
            for x in 0..grid[0].len() as isize {
                if grid[y as usize][x as usize] != '.' {
                    continue;
                }

                let mut options: Vec<char> = Vec::new();
                if can_connect_to(&grid, x - 1, y, Dir::Right)
                    && can_connect_to(&grid, x + 1, y, Dir::Left)
                    && not_connect_to(&grid, x, y - 1, Dir::Down)
                    && not_connect_to(&grid, x, y + 1, Dir::Up)
                {
                    options.push('-');
                }

                if can_connect_to(&grid, x, y - 1, Dir::Down)
                    && can_connect_to(&grid, x, y + 1, Dir::Up)
                    && not_connect_to(&grid, x - 1, y, Dir::Right)
                    && not_connect_to(&grid, x + 1, y, Dir::Left)
                {
                    options.push('|');
                }

                if can_connect_to(&grid, x, y - 1, Dir::Down)
                    && can_connect_to(&grid, x - 1, y, Dir::Right)
                    && not_connect_to(&grid, x + 1, y, Dir::Left)
                    && not_connect_to(&grid, x, y + 1, Dir::Up)
                {
                    options.push('J');
                }

                if can_connect_to(&grid, x, y - 1, Dir::Down)
                    && can_connect_to(&grid, x + 1, y, Dir::Left)
                    && not_connect_to(&grid, x - 1, y, Dir::Right)
                    && not_connect_to(&grid, x, y + 1, Dir::Up)
                {
                    options.push('L');
                }

                if can_connect_to(&grid, x, y + 1, Dir::Up)
                    && can_connect_to(&grid, x + 1, y, Dir::Left)
                    && not_connect_to(&grid, x - 1, y, Dir::Right)
                    && not_connect_to(&grid, x, y - 1, Dir::Down)
                {
                    options.push('F');
                }

                if can_connect_to(&grid, x, y + 1, Dir::Up)
                    && can_connect_to(&grid, x - 1, y, Dir::Right)
                    && not_connect_to(&grid, x + 1, y, Dir::Left)
                    && not_connect_to(&grid, x, y - 1, Dir::Down)
                {
                    options.push('7');
                }

                if options.len() == 1 {
                    grid[y as usize][x as usize] = options[0];
                    continue 'outer;
                }
            }
        }

        return grid;
    }
}

fn move_is_valid(grid: &Vec<Vec<char>>, x: isize, y: isize, dir: Dir) -> Option<(isize, isize)> {
    let (nx, ny) = match dir {
        Dir::Up => (x, y - 1),
        Dir::Down => (x, y + 1),
        Dir::Right => (x + 1, y),
        Dir::Left => (x - 1, y),
    };
    if !is_dot(grid, x,y) && can_connect_to(grid, x, y, dir) && can_connect_to(grid, nx, ny, dir.reverse()) {
        return Some((nx, ny));
    }

    None
}

fn no_loop_at(grid: &Vec<Vec<char>>, nr_disabled: usize, sx: isize, sy: isize) -> bool {
    let mut visited = 0;
    let mut x = sx;
    let mut y = sy;
    let mut last: Option<Dir> = None;

    'outer: loop {
        if x == sx && y == sy && visited != 0 {
            return visited == grid.len() * grid[0].len() - nr_disabled;
        }

        for dir in [Dir::Up, Dir::Right, Dir::Down, Dir::Left] {
            if last == Some(dir.reverse()) {
                continue;
            }
            if let Some((nx, ny)) = move_is_valid(grid, x, y, dir) {
                x = nx;
                y = ny;
                last = Some(dir);
                visited += 1;
                continue 'outer;
            };
        }

        return true;
    }
}

fn options_at(grid: &Vec<Vec<char>>, x: isize, y: isize) -> MoveOptions {
    let mut options: MoveOptions = MoveOptions::empty();
    if can_connect_to(&grid, x - 1, y, Dir::Right)
        && can_connect_to(&grid, x + 1, y, Dir::Left)
        && not_connect_to(&grid, x, y - 1, Dir::Down)
        && not_connect_to(&grid, x, y + 1, Dir::Up)
    {
        options |= MoveOptions::MINUS;
    }

    if can_connect_to(&grid, x, y - 1, Dir::Down)
        && can_connect_to(&grid, x, y + 1, Dir::Up)
        && not_connect_to(&grid, x - 1, y, Dir::Right)
        && not_connect_to(&grid, x + 1, y, Dir::Left)
    {
        options |= MoveOptions::PIPE;
    }

    if can_connect_to(&grid, x, y - 1, Dir::Down)
        && can_connect_to(&grid, x - 1, y, Dir::Right)
        && not_connect_to(&grid, x + 1, y, Dir::Left)
        && not_connect_to(&grid, x, y + 1, Dir::Up)
    {
        options |= MoveOptions::J;
    }

    if can_connect_to(&grid, x, y - 1, Dir::Down)
        && can_connect_to(&grid, x + 1, y, Dir::Left)
        && not_connect_to(&grid, x - 1, y, Dir::Right)
        && not_connect_to(&grid, x, y + 1, Dir::Up)
    {
        options |= MoveOptions::L;
    }

    if can_connect_to(&grid, x, y + 1, Dir::Up)
        && can_connect_to(&grid, x + 1, y, Dir::Left)
        && not_connect_to(&grid, x - 1, y, Dir::Right)
        && not_connect_to(&grid, x, y - 1, Dir::Down)
    {
        options |= MoveOptions::F;
    }

    if can_connect_to(&grid, x, y + 1, Dir::Up)
        && can_connect_to(&grid, x - 1, y, Dir::Right)
        && not_connect_to(&grid, x + 1, y, Dir::Left)
        && not_connect_to(&grid, x, y - 1, Dir::Down)
    {
        options |= MoveOptions::_7;
    }

    options
}

fn solve_aggresive(
    grid: &mut Vec<Vec<char>>,
    nr_open: usize,
    nr_disabled: usize,
    (px, py): (isize, isize),
) -> bool {
    if nr_open == 0 {
        return no_loop_at(grid, nr_disabled, 0, 0);
    }

    if !no_loop_at(grid, nr_disabled, px, py) {
        return false;
    }

    let mut min_options = MoveOptions::all();
    let mut min_x = 0;
    let mut min_y = 0;

    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        let x = px + dx;
        let y = py + dy;
        if !is_dot(grid, x, y) {
            continue;
        }

        let options: MoveOptions = options_at(grid, x, y);

        if options.bits().count_ones() < min_options.bits().count_ones() {
            min_options = options;
            min_x = x;
            min_y = y;
            if min_options.bits() == 0 {
                break;
            }
        }
    }

    if min_options.bits().count_ones() > 1 {
        'outer: for y in 0..grid.len() as isize {
            for x in 0..grid[0].len() as isize {
                if grid[y as usize][x as usize] != '.' {
                    continue;
                }

                let options = options_at(grid, x, y);

                if options.bits().count_ones() < min_options.bits().count_ones() {
                    min_options = options;
                    min_x = x;
                    min_y = y;
                    if min_options.bits().count_ones() <= 1 {
                        break 'outer;
                    }
                }
            }
        }
    }
    for option in min_options.iter() {
        grid[min_y as usize][min_x as usize] = match option {
            MoveOptions::PIPE => '|',
            MoveOptions::MINUS => '-',
            MoveOptions::J => 'J',
            MoveOptions::_7 => '7',
            MoveOptions::L => 'L',
            MoveOptions::F => 'F',
            _ => unreachable!("expected a single pipe flag"),
        };
        if solve_aggresive(grid, nr_open - 1, nr_disabled, (min_x, min_y)) {
            return true;
        }
        grid[min_y as usize][min_x as usize] = '.';
    }

    false
}

fn main() {
    let grid: Vec<Vec<char>> = std::io::stdin()
        .lock()
        .lines()
        .map(|x| x.unwrap().chars().collect())
        .collect();

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            print!("{}", grid[y][x]);
        }
        println!();
    }

    println!();
    println!();
    println!();

    let mut grid = solve(&grid);

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            print!("{}", grid[y][x]);
        }
        println!();
    }

    println!("Part 1: {}", time_to_print(&grid));

    let mut nr_open = 0;
    let mut nr_disabled = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == '.' {
                nr_open += 1;
            }
            if grid[y][x] == '#' {
                nr_disabled += 1;
            }
        }
    }

    assert!(solve_aggresive(&mut grid, nr_open, nr_disabled, (0, 0)));

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            print!("{}", grid[y][x]);
        }
        println!();
    }

    println!("Part 2: {}", time_to_print(&grid));
}
