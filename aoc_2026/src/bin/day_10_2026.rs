use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::str::FromStr;
use util::coord::{Pos, PosI};
use util::split_blocks;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Tile {
    Robot,
    Crystal,
    Path,
    Shelter,
}

impl Tile {
    fn from_char(c: char) -> Tile {
        match c {
            '@' => Tile::Robot,
            '#' => Tile::Crystal,
            'S' => Tile::Shelter,
            _ => Tile::Path,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
struct SingleNode {
    pos: Pos,
    dist: usize,
    heuristic: usize,
}

impl Ord for SingleNode {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.dist + other.heuristic).cmp(&(self.dist + self.heuristic))
    }
}

impl PartialOrd for SingleNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Eq, PartialEq)]
struct BroadcastNode {
    pos: usize,
    dist: usize,
    heuristic: usize,
}

impl Ord for BroadcastNode {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.dist + other.heuristic).cmp(&(self.dist + self.heuristic))
    }
}

impl PartialOrd for BroadcastNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct Labyrinth {
    tiles: Vec<Vec<Tile>>,
    safe_paths: Vec<(Pos, Pos)>,
    nb_cols: usize,
    idx_bits: usize,
    nb_robots: usize,
}

impl Labyrinth {
    fn hash_broadcast_pos(&self, pos: &[Pos]) -> usize {
        // Indexing a Pos(x,y) is simply (x-1) + nb_cols * (y-1)
        // we then shift to the left for used_bits to store the next position
        let mut idx: usize = 0;
        for (i, &Pos(x, y)) in pos.iter().enumerate() {
            //Since all sub-regions are a simple translation, we can shift x to left
            let new_x: usize = (x - 1) - i * (self.nb_cols + 1);
            let new_y: usize = y - 1;
            idx <<= self.idx_bits;
            idx += new_x + self.nb_cols * new_y;
        }
        idx
    }

    fn decode_pos(&self, hash: usize) -> Vec<Pos> {
        let mut rest: usize = hash;
        let mut pos: Vec<Pos> = Vec::new();
        for i in (0..self.nb_robots).rev() {
            let rotated: usize = rest >> self.idx_bits;
            let p_h: usize = rest - (rotated << self.idx_bits);
            let x: usize = p_h % self.nb_cols + 1 + i * (self.nb_cols + 1);
            let y: usize = p_h / self.nb_cols + 1;
            pos.push(Pos(x, y));
            rest = rotated;
        }
        pos.reverse();
        pos
    }

    fn broadcast_heuristic(&self, pos: &[Pos]) -> usize {
        pos.iter()
            .enumerate()
            .map(|(i, p)| p.distance(self.safe_paths[i].1))
            .sum()
    }
    fn broadcast_mode(&self) -> usize {
        let start_pos: Vec<Pos> = self.safe_paths.iter().map(|(pos, _)| *pos).collect();
        let nb_robot: usize = start_pos.len();
        let heuristic: usize = self.broadcast_heuristic(&start_pos);
        let hash_start: usize = self.hash_broadcast_pos(&start_pos);
        let start_node: BroadcastNode = BroadcastNode {
            pos: hash_start,
            dist: 0,
            heuristic,
        };

        let mut queue: BinaryHeap<BroadcastNode> = BinaryHeap::new();
        let mut visited: FxHashMap<usize, usize> = FxHashMap::default();
        queue.push(start_node);
        visited.insert(hash_start, 0);

        while let Some(node) = queue.pop() {
            if node.heuristic == 0 {
                return node.dist / nb_robot;
            };
            let node_pos: Vec<Pos> = self.decode_pos(node.pos);
            let ngbs: Vec<PosI> = vec![PosI(1, 0), PosI(0, 1), PosI(-1, 0), PosI(0, -1)];
            ngbs.into_iter()
                .map(|PosI(d_x, d_y)| {
                    node_pos
                        .iter()
                        .map(|Pos(x, y)| {
                            let new_pos =
                                Pos((*x as isize + d_x) as usize, (*y as isize + d_y) as usize);
                            if self.tiles[new_pos.1][new_pos.0] != Tile::Crystal {
                                new_pos
                            } else {
                                Pos(*x, *y)
                            }
                        })
                        .collect::<Vec<Pos>>()
                })
                .map(|pos| {
                    (
                        self.hash_broadcast_pos(&pos),
                        self.broadcast_heuristic(&pos),
                    )
                })
                .filter(|(hash, _)| match visited.get(hash) {
                    Some(&v) if v > (node.dist + nb_robot) => {
                        visited.insert(*hash, node.dist + nb_robot);
                        true
                    }
                    Some(_) => false,
                    None => {
                        visited.insert(*hash, node.dist + nb_robot);
                        true
                    }
                })
                .map(|(hash, heuristic)| BroadcastNode {
                    pos: hash,
                    dist: node.dist + nb_robot,
                    heuristic,
                })
                .for_each(|n| queue.push(n));
        }
        usize::MAX
    }
    fn a_star(&self, robot: Pos, shelter: Pos) -> usize {
        let start_node: SingleNode = SingleNode {
            pos: robot,
            dist: 0,
            heuristic: shelter.distance(robot),
        };
        let mut queue: BinaryHeap<SingleNode> = BinaryHeap::new();
        let mut visited: FxHashSet<Pos> = FxHashSet::default();
        queue.push(start_node);
        visited.insert(robot);

        while let Some(node) = queue.pop() {
            if node.pos == shelter {
                return node.dist;
            };
            let ngbs: Vec<Pos> = node.pos.neighbours();
            ngbs.iter()
                .filter(|Pos(x, y)| {
                    self.tiles[*y][*x] != Tile::Crystal && visited.insert(Pos(*x, *y))
                })
                .map(|&ngb| SingleNode {
                    pos: ngb,
                    dist: node.dist + 1,
                    heuristic: shelter.distance(ngb),
                })
                .for_each(|n| queue.push(n));
        }
        usize::MAX
    }
    fn solo_mode_sum(&self) -> usize {
        self.safe_paths
            .iter()
            .map(|&(robot, shelter)| self.a_star(robot, shelter))
            .sum()
    }
}

impl FromStr for Labyrinth {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tiles: Vec<Vec<Tile>> = s
            .lines()
            .map(|l| l.chars().map(Tile::from_char).collect())
            .collect();
        let mut robots: Vec<Pos> = Vec::new();
        let mut shelters: Vec<Pos> = Vec::new();
        for (j, row) in tiles.iter().enumerate() {
            for (i, tile) in row.iter().enumerate() {
                match tile {
                    Tile::Robot => robots.push(Pos(i, j)),
                    Tile::Shelter => shelters.push(Pos(i, j)),
                    _ => (),
                }
            }
        }
        let safe_paths: Vec<(Pos, Pos)> = robots.into_iter().zip(shelters).collect();
        // Each region is divided in equal sub-regions,
        // with a robot at the top left and a shelter at the bottom right
        let (Pos(r_x, r_y), Pos(s_x, s_y)) = safe_paths[1];
        let nb_cols: usize = s_x - r_x + 1;
        let nb_rows: usize = s_y - r_y + 1;
        let nb_robots: usize = safe_paths.len();
        // We will index each robot in its sub-region
        let max_idx: usize = nb_cols * nb_rows - 1;
        // Each robot needs a minimum nb of bits to be indexed
        let idx_bits: usize = max_idx.highest_one().unwrap() as usize + 1;
        if (idx_bits * nb_robots) > 64 {
            panic!("Cannot index broadcast positions in this Region");
        }

        Ok(Labyrinth {
            tiles,
            safe_paths,
            nb_cols,
            idx_bits,
            nb_robots,
        })
    }
}

struct CrystalLake {
    regions: Vec<Labyrinth>,
}

impl CrystalLake {
    fn solo_mode_product(&self) -> usize {
        self.regions.iter().map(|l| l.solo_mode_sum()).product()
    }

    fn broadcast_mode_product(&self) -> usize {
        self.regions.iter().map(|l| l.broadcast_mode()).product()
    }
}

impl FromStr for CrystalLake {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let regions: Vec<Labyrinth> = split_blocks(s)
            .iter()
            .map(|block| block.parse().unwrap())
            .collect();
        Ok(CrystalLake { regions })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_10.txt").expect("Cannot open input file");
    let lake: CrystalLake = s.parse().unwrap();
    println!(
        "Part1: The product of the sum of the fewest number of instruction is {}",
        lake.solo_mode_product()
    );
    println!(
        "Part2: The product of the fewest number of instruction in broadcast mode is {}",
        lake.broadcast_mode_product()
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn test_part_1() {
        let lake: CrystalLake = EXAMPLE_1.parse().unwrap();
        assert_eq!(lake.solo_mode_product(), 48384);
    }

    #[test]
    fn test_part_2() {
        let lake: CrystalLake = EXAMPLE_1.parse().unwrap();
        assert_eq!(lake.broadcast_mode_product(), 21 * 16 * 34);
    }
}
