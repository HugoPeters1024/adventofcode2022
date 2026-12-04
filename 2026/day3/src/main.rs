use std::{io::BufRead};

fn main() {
    let grid: Vec<Vec<char>> = std::io::stdin()
        .lock()
        .lines()
        .map(|l| l.unwrap().chars().collect())
        .collect();

    assert!(grid.len() == grid[0].len());

    let mut count = 0;
    for size in 1..grid.len() {
        for y in 0..grid.len() - size {
            for x in 0..grid[0].len() - size {
                if grid[y][x] == '#'
                    && grid[y][x + size] == '#'
                    && grid[y + size][x + size] == '#'
                    && grid[y + size][x] == '#'
                {
                    count += 1;
                }
            }
        }
    }

    println!("Part 1: {count}");

    let has_square = |x: isize, y: isize| {
        if x < 0 || y < 0 || x >= grid[0].len() as isize || y >= grid.len() as isize {
            return false;
        }
        grid[y as usize][x as usize] == '#'
    };

    let mut count = 0;
    for size in 1..grid.len() as isize {
        for dx in 1..=size {
            let dy = size - dx;
            for ystart in 0..grid.len() as isize {
                for xstart in 0..grid[0].len() as isize {
                    let mut x = xstart;
                    let mut y = ystart;

                    if !has_square(x, y) {
                        continue;
                    };
                    x += dx;
                    y += dy;
                    if !has_square(x, y) {
                        continue;
                    };
                    x += dy;
                    y += -dx;
                    if !has_square(x, y) {
                        continue;
                    };
                    x += -dx;
                    y += -dy;
                    if !has_square(x, y) {
                        continue;
                    };

                    count += 1;
                }
            }
        }
    }

    println!("Part 2: {count}");
}
