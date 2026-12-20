use fxhash::{FxHashMap, FxHashSet};
use itertools::Itertools;
use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::anychar;
use nom::character::complete::char;
use nom::combinator::opt;
use nom::sequence::delimited;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::str::FromStr;
use util::split_blocks;

use nom::Parser;
use util::coord::Pos;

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

    fn mundane_ways(&self) {
        let mid: usize = self.size / 2;
        let max: usize = self.size - 1;

        println!("Room {}", self.id);

        if let Some(d) = self.a_star(Pos(0, mid), Pos(mid, 0)) {
            println!("Left to Top : {d}");
        }
        if let Some(d) = self.a_star(Pos(0, mid), Pos(max, mid)) {
            println!("Left to Right : {d}");
        }
        if let Some(d) = self.a_star(Pos(0, mid), Pos(mid, max)) {
            println!("Left to Bot : {d}");
        }
        if let Some(d) = self.a_star(Pos(mid, 0), Pos(max, mid)) {
            println!("Top to Right : {d}");
        }
        if let Some(d) = self.a_star(Pos(mid, 0), Pos(mid, max)) {
            println!("Top to Bot : {d}");
        }
        if let Some(d) = self.a_star(Pos(mid, max), Pos(max, mid)) {
            println!("Bot to Right : {d}");
        }

        println!("######################");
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

struct Workshop {
    rooms: FxHashMap<char, Room>,
    size: usize,
}

impl Workshop {
    fn print_mundanes(&self) {
        self.rooms.values().for_each(|room| room.mundane_ways());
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
        let size: usize = rooms.values().next().unwrap().size;
        Ok(Workshop { rooms, size })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_12.txt").expect("Cannot open input file");
    let workshop: Workshop = s.parse().unwrap();
    workshop.print_mundanes();
    println!("Part1: {}", 0);
    println!("Part2: {}", 0);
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
    fn test() {
        let w: Workshop = EXAMPLE_1.parse().unwrap();
        w.print_mundanes();
        assert_eq!(w.size, 0);
    }
}
