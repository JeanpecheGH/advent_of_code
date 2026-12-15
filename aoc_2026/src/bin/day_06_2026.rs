use nom::IResult;
use nom::character::complete::char;
use nom::multi::separated_list1;
use nom::sequence::separated_pair;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use util::basic_parser::parse_usize;

use nom::Parser;
use util::coord::PosI;

#[derive(Debug)]
struct LightGrid {
    links: HashMap<usize, Vec<usize>>,
}

impl LightGrid {
    fn build_grid(&self) -> Vec<Vec<usize>> {
        // Rebuild the grid.
        let mut grid: Vec<Vec<usize>> = Vec::new();
        let mut used_lights: HashSet<usize> = HashSet::new();
        // Separate IDs in corners, sides, middles.
        let mut corners: HashSet<usize> = HashSet::new();
        let mut sides: HashSet<usize> = HashSet::new();
        for (&k, v) in &self.links {
            let _ = match v.len() {
                2 => corners.insert(k),
                3 => sides.insert(k),
                _ => false,
            };
        }
        // Start from taking any corner (2 neighbors), put it in (0,0)
        let first_corner: usize = corners.iter().next().copied().unwrap();
        used_lights.insert(first_corner);
        grid.push(vec![first_corner]);
        // Take any of the 2 linked sides, put it in (1,0)
        let first_side: usize = self.links[&first_corner].iter().copied().next().unwrap();
        used_lights.insert(first_side);
        grid[0].push(first_side);
        // Build the first row with the 3-neighbors nodes until you reach the second corner.
        let mut next_side: usize = first_side;
        loop {
            let ngbs: Vec<usize> = self.links[&next_side].to_vec();
            let maybe_next: Option<usize> = ngbs
                .iter()
                .filter(|&n| sides.contains(n))
                .find(|&n| !used_lights.contains(n))
                .copied();
            if let Some(next) = maybe_next {
                next_side = next;
                used_lights.insert(next_side);
                grid[0].push(next_side);
            } else {
                let second_corner: usize = ngbs
                    .into_iter()
                    .filter(|n| corners.contains(n))
                    .find(|n| !used_lights.contains(n))
                    .unwrap();
                used_lights.insert(second_corner);
                grid[0].push(second_corner);
                break;
            }
        }
        let grid_len: usize = grid[0].len();
        // Build the rest of the grid using the left and up node for each new node.
        let mut row: usize = 1;
        loop {
            let mut new_row: Vec<usize> = Vec::new();
            // Add the first side
            let ngbs: Vec<usize> = self.links[&grid[row - 1][0]].to_vec();
            let next: usize = ngbs
                .iter()
                .filter(|&n| sides.contains(n))
                .find(|&n| !used_lights.contains(n))
                .copied()
                .unwrap_or_else(|| {
                    ngbs.iter()
                        .filter(|&n| corners.contains(n))
                        .find(|&n| !used_lights.contains(n))
                        .copied()
                        .unwrap()
                });
            new_row.push(next);
            used_lights.insert(next);
            // Complete the row
            for i in 1..grid_len {
                let left: usize = new_row[i - 1];
                let top: usize = grid[row - 1][i];
                let left_ngbs: Vec<usize> = self.links[&left].to_vec();
                let top_ngbs: Vec<usize> = self.links[&top].to_vec();
                let next: usize = left_ngbs
                    .into_iter()
                    .filter(|n| top_ngbs.contains(n))
                    .find(|n| !used_lights.contains(n))
                    .unwrap();
                new_row.push(next);
                used_lights.insert(next);
            }
            grid.push(new_row);
            row += 1;
            if used_lights.len() == self.links.len() {
                break;
            }
        }
        grid
    }

    fn solve(&self, target_1: PosI, target_2: PosI) -> (usize, PosI) {
        let grid: Vec<Vec<usize>> = self.build_grid();

        let grid_len: usize = grid[0].len();
        let grid_height: usize = grid.len();

        let center: usize = grid[grid_height / 2][grid_len / 2];

        let mut light_1: PosI = PosI(0, 0);
        let mut light_2: PosI = PosI(0, 0);
        let mut light_2026: PosI = PosI(0, 0);

        for (y, row) in grid.iter().enumerate() {
            for (x, id) in row.iter().enumerate() {
                match id {
                    1 => light_1 = PosI(x as isize, y as isize),
                    2 => light_2 = PosI(x as isize, y as isize),
                    2026 => light_2026 = PosI(x as isize, y as isize),
                    _ => (),
                }
            }
        }

        let mut actual_1_2: PosI = light_1.sub(light_2);
        let target_1_2: PosI = target_1.sub(target_2);
        // 4 differences can happen
        // swap x and y
        if actual_1_2.0.abs() != target_1_2.0.abs() {
            actual_1_2 = PosI(actual_1_2.1, actual_1_2.0);
            light_1 = PosI(light_1.1, light_1.0);
            light_2026 = PosI(light_2026.1, light_2026.0);
        }
        // reverse x
        if actual_1_2.0 != target_1_2.0 {
            light_1.0 = grid_len as isize - light_1.0;
            light_2026.0 = grid_len as isize - light_2026.0;
        }
        // reverse y
        if actual_1_2.1 != target_1_2.1 {
            light_1.1 = grid_len as isize - light_1.1;
            light_2026.1 = grid_height as isize - light_2026.1;
        }
        // Add constant (x,y)
        let diff: PosI = target_1.sub(light_1);
        light_2026 = light_2026.add(diff);

        (center, light_2026)
    }
}

impl FromStr for LightGrid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_linked(s: &str) -> IResult<&str, (usize, Vec<usize>)> {
            let (s, (id, ngbs)) = separated_pair(
                parse_usize,
                char('-'),
                separated_list1(char(','), parse_usize),
            )
            .parse(s)?;
            Ok((s, (id, ngbs)))
        }

        let mut links = HashMap::new();
        for (id, ngbs) in s.lines().map(|l| parse_linked(l).unwrap().1) {
            for &ngb in &ngbs {
                links.entry(ngb).or_insert_with(Vec::new).push(id);
            }
            links.entry(id).or_insert_with(Vec::new).extend(ngbs);
        }

        Ok(LightGrid { links })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_06.txt").expect("Cannot open input file");
    let grid: LightGrid = s.parse().unwrap();
    let (center, light_2026) = grid.solve(PosI(47, 30), PosI(29, 59));
    println!(
        "Part1: The light ID in the center of the grid is {}",
        center
    );
    println!(
        "Part2: The actual coordinates of light ID 2026 are {},{}",
        light_2026.0, light_2026.1
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_part_1() {
        let grid: LightGrid = EXAMPLE_1.parse().unwrap();
        assert_eq!(grid.solve(PosI(0, 0), PosI(0, 0)).0, 6);
    }
}
