use itertools::Itertools;
use nom::IResult;
use nom::bytes::complete::tag;
use nom::character::anychar;
use nom::character::complete::char;
use nom::combinator::opt;
use nom::sequence::delimited;
use rayon::iter::IntoParallelRefIterator;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::str::FromStr;
use util::orientation::Dir;
use util::split_blocks;

use nom::Parser;
use rayon::prelude::*;
use util::coord::Pos;

struct BiMap {
    map: FxHashMap<Dir, Vec<(Dir, usize)>>,
}

impl BiMap {
    fn new() -> Self {
        let map: FxHashMap<Dir, Vec<(Dir, usize)>> = FxHashMap::default();
        BiMap { map }
    }

    fn insert(&mut self, from: Dir, to: Dir, dist: usize) {
        self.map.entry(from).or_default().push((to, dist));
        self.map.entry(to).or_default().push((from, dist));
    }

    fn get(&self, key: &Dir) -> Option<&Vec<(Dir, usize)>> {
        self.map.get(key)
    }

    fn contains(&self, key: &Dir) -> bool {
        self.map.contains_key(key)
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct RoomNode {
    pos: Pos,
    steps: usize,
    heuristic: usize,
}

impl PartialOrd<Self> for RoomNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RoomNode {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.steps + other.heuristic).cmp(&(self.steps + self.heuristic))
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct RecursiveNode {
    pos: Pos,
    dir: Dir,
    steps: usize,
    heuristic: usize,
}

impl PartialOrd<Self> for RecursiveNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RecursiveNode {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.steps + other.heuristic).cmp(&(self.steps + self.heuristic))
    }
}

#[derive(Debug)]
struct Room {
    id: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<bool>>,
    size: usize,
}

impl Room {
    fn a_star(&self, start: Pos, end: Pos) -> Option<usize> {
        let start_node: RoomNode = RoomNode {
            pos: start,
            steps: 0,
            heuristic: start.distance(end),
        };
        let mut visited: FxHashSet<Pos> = FxHashSet::default();
        visited.insert(start);
        let mut queue: BinaryHeap<RoomNode> = BinaryHeap::new();
        queue.push(start_node);

        while let Some(n) = queue.pop() {
            if n.pos == end {
                return Some(n.steps);
            }
            let ngbs: Vec<Pos> = n.pos.neighbours_safe(self.size, self.size);
            ngbs.into_iter()
                .filter(|&pos| self.mundane[pos.1][pos.0] && visited.insert(pos))
                .for_each(|pos| {
                    let new_node: RoomNode = RoomNode {
                        pos,
                        steps: n.steps + 1,
                        heuristic: pos.distance(end),
                    };
                    queue.push(new_node);
                })
        }
        None
    }

    fn recursive_pos(&self, Pos(x, y): Pos, dir: Dir, level: usize) -> Pos {
        let mul: usize = self.size.pow(level as u32);
        let mid: usize = mul / 2;
        let max: usize = mul - 1;
        // Compute the (0,0) position in the square
        let Pos(i, j): Pos = Pos(x * mul, y * mul);
        // Add the dir
        match dir {
            Dir::North => Pos(i + mid, j),
            Dir::East => Pos(i + max, j + mid),
            Dir::South => Pos(i + mid, j + max),
            Dir::West => Pos(i, j + mid),
        }
    }

    fn recursive_dist(
        &self,
        pos: Pos,
        dir: Dir,
        end_pos: Pos,
        end_dir: Dir,
        level: usize,
    ) -> usize {
        let current: Pos = self.recursive_pos(pos, dir, level);
        let end: Pos = self.recursive_pos(end_pos, end_dir, level);
        current.distance(end)
    }

    fn recursive_a_star(
        &self,
        start_pos: Pos,
        start_dir: Dir,
        end_pos: Pos,
        end_dir: Dir,
        level: usize,
        map: &FxHashMap<char, BiMap>,
    ) -> Option<usize> {
        let start_node: RecursiveNode = RecursiveNode {
            pos: start_pos,
            dir: start_dir,
            steps: 0,
            heuristic: self.recursive_dist(start_pos, start_dir, end_pos, end_dir, level),
        };

        let mut queue: BinaryHeap<RecursiveNode> = BinaryHeap::new();
        queue.push(start_node);

        while let Some(n) = queue.pop() {
            let c: char = self.recursive[n.pos.1][n.pos.0];
            if n.pos == end_pos {
                if n.dir == end_dir {
                    return Some(n.steps);
                } else {
                    //Add the dist from here to the end en requeue, there could be better ways
                    let v = map.get(&c).unwrap().get(&n.dir).unwrap();
                    for &(dir, steps) in v {
                        if dir == end_dir {
                            let new_node: RecursiveNode = RecursiveNode {
                                pos: end_pos,
                                dir: end_dir,
                                steps: n.steps + steps,
                                heuristic: 0,
                            };
                            queue.push(new_node);
                        }
                    }
                    continue;
                }
            }
            if let Some(ngbs) = map.get(&c).unwrap().get(&n.dir) {
                ngbs.iter()
                    //Filter exisiting ngb
                    //Filter ngb with path from this dir
                    .filter_map(|&(dir, steps)| {
                        if let Some(new_pos) = n.pos.to_dir_protected(dir, self.size, self.size) {
                            let new_dir: Dir = dir.half_turn();
                            let ngb_char: char = self.recursive[new_pos.1][new_pos.0];
                            if map.get(&ngb_char).unwrap().contains(&new_dir) {
                                Some((new_pos, new_dir, steps))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    })
                    .for_each(|(pos, dir, steps)| {
                        let new_node: RecursiveNode = RecursiveNode {
                            pos,
                            dir,
                            // We add 1 steps to move between the rooms
                            steps: n.steps + steps + 1,
                            heuristic: self.recursive_dist(pos, dir, end_pos, end_dir, level),
                        };
                        queue.push(new_node);
                    });
            }
        }
        None
    }

    fn pos_from_dir(&self, dir: Dir) -> Pos {
        let mid: usize = self.size / 2;
        let max: usize = self.size - 1;
        match dir {
            Dir::North => Pos(mid, 0),
            Dir::East => Pos(max, mid),
            Dir::South => Pos(mid, max),
            Dir::West => Pos(0, mid),
        }
    }

    fn mundane_ways(&self) -> BiMap {
        let mut map: BiMap = BiMap::new();

        for [&from, &to] in [Dir::North, Dir::East, Dir::South, Dir::West]
            .iter()
            .array_combinations()
        {
            let start: Pos = self.pos_from_dir(from);
            let end: Pos = self.pos_from_dir(to);
            self.a_star(start, end)
                .into_iter()
                .for_each(|d| map.insert(from, to, d));
        }
        map
    }

    fn recursive_ways(&self, level: usize, previous_map: &FxHashMap<char, BiMap>) -> BiMap {
        let mut map: BiMap = BiMap::new();

        // We assume each room at each level only has 1 opening in the middle of each side at most
        for [&from, &to] in [Dir::North, Dir::East, Dir::South, Dir::West]
            .iter()
            .array_combinations()
        {
            let start: Pos = self.pos_from_dir(from);
            let end: Pos = self.pos_from_dir(to);
            self.recursive_a_star(start, from, end, to, level, previous_map)
                .into_iter()
                .for_each(|d| map.insert(from, to, d));
        }
        map
    }

    fn from_schematic(schematic: &[&str]) -> Self {
        fn parse_id(s: &str) -> IResult<&str, char> {
            // Room "T":
            let (s, _) = opt(char('\r')).parse(s)?;
            let (s, _) = opt(char('\n')).parse(s)?;
            let (s, id) = delimited(tag("Room \""), anychar, char('"')).parse(s)?;
            Ok((s, id))
        }

        let id = parse_id(schematic[0]).unwrap().1;
        let recursive: Vec<Vec<char>> = schematic[1]
            .lines()
            .map(|line| line.chars().collect())
            .collect();
        let mundane: Vec<Vec<bool>> = schematic[2]
            .lines()
            .map(|line| line.chars().map(|c| c == '.').collect())
            .collect();

        let size: usize = recursive.len();
        Room {
            id,
            recursive,
            mundane,
            size,
        }
    }
}

#[derive(Debug)]
struct Workshop {
    rooms: FxHashMap<char, Room>,
}

impl Workshop {
    fn compute_mundanes(&self) -> FxHashMap<char, BiMap> {
        self.rooms
            .par_iter()
            .map(|(&id, room)| (id, room.mundane_ways()))
            .collect()
    }

    fn compute_recursive(&self, level: usize) -> FxHashMap<char, BiMap> {
        if level == 0 {
            self.compute_mundanes()
        } else {
            let previous_map = self.compute_recursive(level - 1);
            self.rooms
                .par_iter()
                .map(|(&id, room)| (id, room.recursive_ways(level, &previous_map)))
                .collect()
        }
    }

    fn traverse_room(&self, id: char, level: usize) -> usize {
        let map: FxHashMap<char, BiMap> = self.compute_recursive(level);
        let v = map.get(&id).unwrap().get(&Dir::West).unwrap();
        v.iter()
            .filter_map(|&(dir, dist)| if dir == Dir::East { Some(dist) } else { None })
            .next()
            .unwrap()
    }
}

impl FromStr for Workshop {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rooms: FxHashMap<char, Room> = split_blocks(s)
            .chunks(3)
            .map(|chunk| {
                let room = Room::from_schematic(chunk);
                (room.id, room)
            })
            .collect();
        Ok(Workshop { rooms })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_12.txt").expect("Cannot open input file");
    let workshop: Workshop = s.parse().unwrap();
    println!(
        "Part1: You can go through the workshop in {} steps",
        workshop.traverse_room('T', 9)
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[test]
    fn test_1() {
        let workshop: Workshop = EXAMPLE_1.parse().unwrap();
        assert_eq!(workshop.traverse_room('T', 1), 40);
    }

    #[test]
    fn test_2() {
        let workshop: Workshop = EXAMPLE_1.parse().unwrap();
        assert_eq!(workshop.traverse_room('T', 9), 19472200);
    }
}
