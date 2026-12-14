use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

#[derive(Debug)]
struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
    width: usize,
    height: usize,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
enum Opening {
    North,
    East,
    South,
    West,
}

impl Opening {
    fn coord(&self, width: usize, height: usize) -> (usize, usize) {
        match self {
            Opening::North => (width / 2, 0),
            Opening::East => (width - 1, height / 2),
            Opening::South => (width / 2, height - 1),
            Opening::West => (0, height / 2),
        }
    }
}

fn shortest_mundane_distance(room: &Room, start: Opening, end: Opening) -> Option<usize> {
    let mut work: VecDeque<((usize, usize), usize)> = VecDeque::new();
    work.push_back((start.coord(room.width, room.height), 0));
    let mut visited: HashSet<(usize, usize)> = HashSet::new();

    while let Some(((x, y), steps)) = work.pop_front() {
        if !visited.insert((x, y)) {
            continue;
        }

        if (x, y) == end.coord(room.width, room.height) {
            return Some(steps);
        }

        if x > 0 && room.mundane[y][x - 1] == '.' {
            work.push_back(((x - 1, y), steps + 1));
        }
        if x < room.width - 1 && room.mundane[y][x + 1] == '.' {
            work.push_back(((x + 1, y), steps + 1));
        }
        if y > 0 && room.mundane[y - 1][x] == '.' {
            work.push_back(((x, y - 1), steps + 1));
        }
        if y < room.height - 1 && room.mundane[y + 1][x] == '.' {
            work.push_back(((x, y + 1), steps + 1));
        }
    }

    None
}

fn shortest_distance_between(
    cache: &mut HashMap<(char, Opening, Opening, usize), Option<usize>>,
    rooms: &HashMap<char, Room>,
    room_name: char,
    start: Opening,
    end: Opening,
    expansions: usize,
) -> Option<usize> {
    let room = rooms.get(&room_name).unwrap();
    let cache_key = (room.name.clone(), start, end, expansions);

    if let Some(cached) = cache.get(&cache_key) {
        return *cached;
    }

    if expansions > 8 {
        let answer = shortest_mundane_distance(room, start, end);
        cache.insert(cache_key, answer);
        return answer;
    }

    let mut work: BinaryHeap<(Reverse<usize>, (usize, usize), Opening)> = BinaryHeap::new();
    let mut visited: HashSet<((usize, usize), Opening)> = HashSet::new();
    work.push((Reverse(0), start.coord(room.width, room.height), start));

    while let Some((Reverse(steps), (x, y), current_opening)) = work.pop() {
        if !visited.insert(((x, y), current_opening)) {
            continue;
        }

        if (x, y) == end.coord(room.width, room.height) && current_opening == end {
            cache.insert(cache_key, Some(steps));
            return Some(steps);
        }

        // Either move to a different opening within the same room:
        for next_opening in [Opening::North, Opening::East, Opening::South, Opening::West] {
            if next_opening == current_opening {
                continue;
            }

            if let Some(steps_taken) = shortest_distance_between(
                cache,
                rooms,
                room.recursive[y][x],
                current_opening,
                next_opening,
                expansions + 1,
            ) {
                work.push((Reverse(steps + steps_taken), (x, y), next_opening));
            }
        }

        // Or move to the adjecant room
        if x > 0 && current_opening == Opening::West {
            work.push((Reverse(steps + 1), (x - 1, y), Opening::East));
        }

        if x < room.width - 1 && current_opening == Opening::East {
            work.push((Reverse(steps + 1), (x + 1, y), Opening::West));
        }

        if y > 0 && current_opening == Opening::North {
            work.push((Reverse(steps + 1), (x, y - 1), Opening::South));
        }

        if y < room.height - 1 && current_opening == Opening::South {
            work.push((Reverse(steps + 1), (x, y + 1), Opening::North));
        }
    }

    cache.insert(cache_key, None);
    None
}

fn main() {
    let rooms: HashMap<char, Room> = parse_input().into_iter().map(|x| (x.name, x)).collect();
    let mut cache = HashMap::new();
    let answer = shortest_distance_between(
        &mut cache,
        &rooms,
        'T',
        Opening::West,
        Opening::East,
        0
    ).expect("No solution!");
    println!("Part 1: {}", answer);
}

fn parse_input() -> Vec<Room> {
    let lines = std::io::stdin()
        .lines()
        .map(|x| x.unwrap())
        .collect::<Vec<_>>();
    let mut input_needle = 0;

    let mut rooms: Vec<Room> = Vec::new();

    while input_needle < lines.len() {
        let name =
            sscanf::sscanf!(&lines[input_needle], "Room \"{char}\":").expect(&lines[input_needle]);
        input_needle += 2;

        let mut recursive: Vec<Vec<char>> = Vec::new();

        while !lines[input_needle].is_empty() {
            recursive.push(lines[input_needle].chars().collect());
            input_needle += 1;
        }

        input_needle += 1;

        let mut mundane: Vec<Vec<char>> = Vec::new();

        while !lines[input_needle].is_empty() {
            mundane.push(lines[input_needle].chars().collect());
            input_needle += 1;
        }
        input_needle += 2;

        let width = mundane[0].len();
        let height = mundane.len();

        rooms.push(Room {
            name,
            recursive,
            mundane,
            width,
            height,
        });
    }

    rooms
}
