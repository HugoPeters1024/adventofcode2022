use std::collections::{HashSet, VecDeque};

fn solve_grid(grid: &Vec<Vec<char>>, robot_x: usize, robot_y: usize) -> usize {
    let mut work: VecDeque<(usize, usize, usize)> = VecDeque::new();
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    work.push_front((robot_x, robot_y, 0));

    while let Some((x, y, dist)) = work.pop_front() {
        if !visited.insert((x, y)) {
            continue;
        }

        if grid[y][x] == 'S' {
            return dist;
        }

        if x > 0 && grid[y][x - 1] != '#' {
            work.push_back((x - 1, y, dist + 1));
        }

        if y > 0 && grid[y - 1][x] != '#' {
            work.push_back((x, y - 1, dist + 1));
        }

        if x < grid[0].len() - 1 && grid[y][x + 1] != '#' {
            work.push_back((x + 1, y, dist + 1));
        }

        if y < grid.len() - 1 && grid[y + 1][x] != '#' {
            work.push_back((x, y + 1, dist + 1));
        }
    }

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            print!(
                "{}",
                if visited.contains(&(x, y)) {
                    'x'
                } else {
                    grid[y][x]
                }
            );
        }
        println!();
    }
    panic!();
}

fn solve_broadcast(grid: &Vec<Vec<char>>, start_robots: Vec<(usize, usize)>) -> usize {
    let mut work: VecDeque<(Vec<(usize, usize)>, usize)> = VecDeque::new();
    let mut visited: HashSet<Vec<(usize, usize)>> = HashSet::new();

    work.push_front((start_robots, 0));

    while let Some((robots, dist)) = work.pop_front() {
        if !visited.insert(robots.clone()) {
            continue;
        }

        if robots.iter().all(|(x, y)| grid[*y][*x] == 'S') {
            return dist;
        }

        let mut next: Vec<(Vec<(usize, usize)>, usize)> = (0..4)
            .map(|dir| {
                let mut new_robots = robots.clone();
                let mut changed = 0;
                for (x, y) in new_robots.iter_mut() {
                    match dir {
                        0 => {
                            if *x > 0 && grid[*y][*x - 1] != '#' {
                                *x -= 1;
                                changed += 1;
                            }
                        }
                        1 => {
                            if *y > 0 && grid[*y - 1][*x] != '#' {
                                *y -= 1;
                                changed += 1;
                            }
                        }
                        2 => {
                            if *x < grid[0].len() - 1 && grid[*y][*x + 1] != '#' {
                                *x += 1;
                                changed += 1;
                            }
                        }
                        3 => {
                            if *y < grid.len() - 1 && grid[*y + 1][*x] != '#' {
                                *y += 1;
                                changed += 1;
                            }
                        }
                        _ => panic!(),
                    }
                }
                (new_robots, changed)
            })
            .collect();
        next.sort_by_key(|x| x.1);
        for (new_robots, _) in next.into_iter().rev() {
            work.push_back((new_robots, dist + 1));
        }
    }

    panic!()
}

fn main() {
    let mut grids: Vec<Vec<Vec<char>>> = Vec::new();
    let mut acc: Vec<Vec<char>> = Vec::new();

    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        if line.is_empty() {
            grids.push(acc.clone());
            acc.clear();
            continue;
        }

        acc.push(line.chars().collect());
    }

    let mut product = 1;
    for grid in grids.iter() {
        let mut sum = 0;
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] == '@' {
                    sum += solve_grid(grid, x, y);
                }
            }
        }
        dbg!(sum);
        product *= sum;
    }

    println!("Part 1: {}", product);

    let mut product = 1;
    for grid in grids.iter() {
        let mut robots = Vec::new();
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] == '@' {
                    robots.push((x, y));
                }
            }
        }
        let sum = solve_broadcast(grid, robots);
        dbg!(sum);
        product *= sum;
    }

    println!("Part 2: {}", product);
}
