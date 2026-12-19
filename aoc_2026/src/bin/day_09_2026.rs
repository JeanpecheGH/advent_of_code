use std::str::FromStr;
use util::coord::Pos;
use util::orientation::Dir;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Trace {
    Obstruction,
    Vertical,
    Horizontal,
    BotRight,
    BotLeft,
    TopRight,
    TopLeft,
    Damaged,
}

impl Trace {
    fn from_char(c: char) -> Trace {
        match c {
            '#' => Trace::Obstruction,
            '|' => Trace::Vertical,
            '-' => Trace::Horizontal,
            'F' => Trace::BotRight,
            '7' => Trace::BotLeft,
            'L' => Trace::TopRight,
            'J' => Trace::TopLeft,
            _ => Trace::Damaged,
        }
    }

    fn print_time(&self) -> usize {
        match self {
            Trace::Obstruction => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::BotRight => 5,
            Trace::BotLeft => 7,
            Trace::TopRight => 11,
            Trace::TopLeft => 13,
            Trace::Damaged => 0,
        }
    }

    fn from_neighbors(
        top: Option<bool>,
        right: Option<bool>,
        bot: Option<bool>,
        left: Option<bool>,
    ) -> Trace {
        match (top, right, bot, left) {
            (Some(true), _, Some(true), _) | (_, Some(false), _, Some(false)) => Trace::Vertical,
            (_, Some(true), _, Some(true)) | (Some(false), _, Some(false), _) => Trace::Horizontal,
            (_, Some(true), Some(true), _) | (Some(false), _, _, Some(false)) => Trace::BotRight,
            (_, _, Some(true), Some(true)) | (Some(false), Some(false), _, _) => Trace::BotLeft,
            (Some(true), Some(true), _, _) | (_, _, Some(false), Some(false)) => Trace::TopRight,
            (Some(true), _, _, Some(true)) | (_, Some(false), Some(false), _) => Trace::TopLeft,
            _ => Trace::Damaged,
        }
    }

    fn possible_from_neighbors(
        top: Option<bool>,
        right: Option<bool>,
        bot: Option<bool>,
        left: Option<bool>,
    ) -> Option<(Trace, Trace)> {
        match (top, right, bot, left) {
            (Some(true), Some(false), _, _) => Some((Trace::Vertical, Trace::TopLeft)),
            (Some(true), _, Some(false), _) => Some((Trace::TopRight, Trace::TopLeft)),
            (Some(true), _, _, Some(false)) => Some((Trace::Vertical, Trace::TopRight)),
            (Some(false), Some(true), _, _) => Some((Trace::Horizontal, Trace::BotRight)),
            (_, Some(true), Some(false), _) => Some((Trace::Horizontal, Trace::TopRight)),
            (_, Some(true), _, Some(false)) => Some((Trace::BotRight, Trace::TopRight)),
            (Some(false), _, Some(true), _) => Some((Trace::BotRight, Trace::BotLeft)),
            (_, Some(false), Some(true), _) => Some((Trace::Vertical, Trace::BotLeft)),
            (_, _, Some(true), Some(false)) => Some((Trace::Vertical, Trace::BotRight)),
            (Some(false), _, _, Some(true)) => Some((Trace::Horizontal, Trace::BotLeft)),
            (_, Some(false), _, Some(true)) => Some((Trace::BotLeft, Trace::TopLeft)),
            (_, _, Some(false), Some(true)) => Some((Trace::Horizontal, Trace::TopLeft)),
            _ => None,
        }
    }

    fn is_connected(&self, dir: Dir) -> Option<bool> {
        match (self, dir) {
            (Trace::Obstruction, _)
            | (Trace::Vertical, Dir::East | Dir::West)
            | (Trace::Horizontal, Dir::North | Dir::South)
            | (Trace::BotRight, Dir::North | Dir::West)
            | (Trace::BotLeft, Dir::North | Dir::East)
            | (Trace::TopLeft, Dir::East | Dir::South)
            | (Trace::TopRight, Dir::South | Dir::West) => Some(false),
            (Trace::Vertical, Dir::North | Dir::South)
            | (Trace::Horizontal, Dir::East | Dir::West)
            | (Trace::BotRight, Dir::East | Dir::South)
            | (Trace::BotLeft, Dir::South | Dir::West)
            | (Trace::TopLeft, Dir::North | Dir::West)
            | (Trace::TopRight, Dir::North | Dir::East) => Some(true),
            (Trace::Damaged, _) => None,
        }
    }

    fn next_dir(&self, dir: Dir) -> Option<Dir> {
        if let Some(true) = self.is_connected(dir) {
            match (self, dir) {
                (Trace::Vertical, Dir::North) => Some(Dir::South),
                (Trace::Vertical, Dir::South) => Some(Dir::North),
                (Trace::Horizontal, Dir::East) => Some(Dir::West),
                (Trace::Horizontal, Dir::West) => Some(Dir::East),
                (Trace::BotRight, Dir::East) => Some(Dir::South),
                (Trace::BotRight, Dir::South) => Some(Dir::East),
                (Trace::BotLeft, Dir::West) => Some(Dir::South),
                (Trace::BotLeft, Dir::South) => Some(Dir::West),
                (Trace::TopRight, Dir::North) => Some(Dir::East),
                (Trace::TopRight, Dir::East) => Some(Dir::North),
                (Trace::TopLeft, Dir::North) => Some(Dir::West),
                (Trace::TopLeft, Dir::West) => Some(Dir::North),
                _ => None,
            }
        } else {
            None
        }
    }
}

#[derive(Clone)]
struct Mainboard {
    grid: Vec<Vec<Trace>>,
    size: usize,
    nb_obs: usize,
}

impl Mainboard {
    fn new_board_from(&self, new_grid: Vec<Vec<Trace>>) -> Mainboard {
        Mainboard {
            grid: new_grid,
            size: self.size,
            nb_obs: self.nb_obs,
        }
    }

    fn at(&self, pos: Pos) -> Trace {
        self.grid[pos.1][pos.0]
    }

    fn get_neighbors(
        &self,
        Pos(x, y): Pos,
        grid: &[Vec<Trace>],
    ) -> (Option<bool>, Option<bool>, Option<bool>, Option<bool>) {
        let top: Option<bool> = if y == 0 {
            Some(false)
        } else {
            grid[y - 1][x].is_connected(Dir::South)
        };
        let right: Option<bool> = if x == self.size - 1 {
            Some(false)
        } else {
            grid[y][x + 1].is_connected(Dir::West)
        };
        let bot: Option<bool> = if y == self.size - 1 {
            Some(false)
        } else {
            grid[y + 1][x].is_connected(Dir::North)
        };
        let left: Option<bool> = if x == 0 {
            Some(false)
        } else {
            grid[y][x - 1].is_connected(Dir::East)
        };
        (top, right, bot, left)
    }

    fn repair(&mut self) {
        // Repair traces until you can't anymore
        loop {
            let mut repaired: usize = 0;
            for j in 0..self.size {
                for i in 0..self.size {
                    if self.grid[j][i] == Trace::Damaged {
                        let (top, right, bot, left) = self.get_neighbors(Pos(i, j), &self.grid);
                        let new_trace = Trace::from_neighbors(top, right, bot, left);
                        if new_trace != Trace::Damaged {
                            self.grid[j][i] = new_trace;
                            repaired += 1;
                        }
                    }
                }
            }
            if repaired == 0 {
                break;
            }
        }
    }
    fn print_time(&self) -> usize {
        let mut time: usize = 0;
        for (j, row) in self.grid.iter().enumerate() {
            for (i, t) in row.iter().enumerate() {
                time += t.print_time() * (1 + j + i * 1000);
            }
        }
        time
    }

    fn full_circuit(&self, start: Pos) -> Option<bool> {
        let mut circuit_len: usize = 1;
        let start_trace: Trace = self.at(start);
        // Pick any valid starting direction
        let start_dir = [Dir::North, Dir::South, Dir::West, Dir::East]
            .iter()
            .find_map(|&dir| start_trace.next_dir(dir))
            .unwrap();
        let mut next_pos: Pos = start.to_dir(start_dir);
        let mut next_provenance: Dir = start_dir.half_turn();
        let mut next_trace: Trace = self.at(next_pos);
        // Follow the traces until you come back to start
        while next_pos != start {
            let next_dir = next_trace.next_dir(next_provenance)?;
            next_pos = next_pos.to_dir(next_dir);
            next_provenance = next_dir.half_turn();
            next_trace = self.at(next_pos);
            circuit_len += 1;
        }
        let target_len: usize = self.size * self.size - self.nb_obs;
        Some(circuit_len == target_len)
    }

    // Searching every damaged trace that allows 2 solutions
    // If any of the options causes a sub-circuit, pick the other
    fn complete(&mut self) -> bool {
        let mut added = false;
        for j in 0..self.size {
            for i in 0..self.size {
                let pos: Pos = Pos(i, j);
                let t: Trace = self.at(pos);
                if t == Trace::Damaged {
                    let (top, right, bot, left) = self.get_neighbors(pos, &self.grid);
                    if let Some((left, right)) =
                        Trace::possible_from_neighbors(top, right, bot, left)
                    {
                        let mut current_grid: Vec<Vec<Trace>> = self.grid.clone();
                        current_grid[j][i] = left;
                        let mut current_board = self.new_board_from(current_grid);
                        current_board.repair();
                        match current_board.full_circuit(pos) {
                            Some(true) => {
                                self.grid[j][i] = left;
                                self.repair();
                                added = true;
                                continue;
                            }
                            Some(false) => {
                                self.grid[j][i] = right;
                                self.repair();
                                added = true;
                                continue;
                            }
                            None => {
                                let mut current_grid: Vec<Vec<Trace>> = self.grid.clone();
                                current_grid[j][i] = right;
                                let mut current_board = self.new_board_from(current_grid);
                                current_board.repair();
                                match current_board.full_circuit(pos) {
                                    Some(true) => {
                                        self.grid[j][i] = right;
                                        self.repair();
                                        added = true;
                                    }
                                    Some(false) => {
                                        self.grid[j][i] = left;
                                        self.repair();
                                        added = true;
                                    }
                                    None => (),
                                }
                            }
                        }
                    }
                }
            }
        }
        added
    }

    fn build_circuit(&mut self) -> (usize, usize) {
        self.repair();
        let first_repair_time: usize = self.print_time();

        while self.complete() {
            //
        }

        let closing_time: usize = if let Some(true) = self.full_circuit(Pos(0, 0)) {
            self.print_time()
        } else {
            0
        };
        (first_repair_time, closing_time)
    }
}

impl FromStr for Mainboard {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let grid: Vec<Vec<Trace>> = s
            .lines()
            .map(|l| l.chars().map(Trace::from_char).collect())
            .collect();
        let size: usize = grid.len();
        let nb_obs: usize = grid
            .iter()
            .map(|row| row.iter().filter(|&&t| t == Trace::Obstruction).count())
            .sum();
        Ok(Mainboard { grid, size, nb_obs })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_09.txt").expect("Cannot open input file");
    let mut board: Mainboard = s.parse().unwrap();
    let (first_repair_time, closing_time) = board.build_circuit();
    println!(
        "Part1: We need {} seconds to print the repaired mainboard",
        first_repair_time
    );
    println!(
        "Part2: A fully connected circuit would take {} seconds to print",
        closing_time
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "...#..
......
F...F.
L..7..
......
...#..
";

    const EXAMPLE_2: &str = "F-7
|#|
L-J
";

    const EXAMPLE_3: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn test_1_part_1() {
        let mut board: Mainboard = EXAMPLE_1.parse().unwrap();
        assert_eq!(board.build_circuit(), (290521, 662985));
    }

    #[test]
    fn test_2_part_1() {
        let mut board: Mainboard = EXAMPLE_2.parse().unwrap();
        assert_eq!(board.build_circuit(), (50104, 50104));
    }

    #[test]
    fn test_3_part_1() {
        let mut board: Mainboard = EXAMPLE_3.parse().unwrap();
        assert_eq!(board.build_circuit(), (1853455, 2663193));
    }
}
