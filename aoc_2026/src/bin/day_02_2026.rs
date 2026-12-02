use std::str::FromStr;

#[derive(Copy, Clone)]
enum Waypoint {
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Red,
}

impl Waypoint {
    fn from_char(c: char) -> Option<Waypoint> {
        match c {
            'o' => Some(Waypoint::Orange),
            'y' => Some(Waypoint::Yellow),
            'g' => Some(Waypoint::Green),
            'b' => Some(Waypoint::Blue),
            'v' => Some(Waypoint::Violet),
            'r' => Some(Waypoint::Red),
            _ => None,
        }
    }

    fn distance(&self, other: &Self) -> usize {
        // Compute the remainder in the range [1;6] instead of [0;5]
        (((*other as isize - *self as isize - 1) % 6 + 6) % 6 + 1) as usize
    }
}

struct Program {
    waypoints: Vec<Waypoint>,
}

impl Program {
    fn distance_traveled(&self) -> usize {
        self.waypoints
            .windows(2)
            .map(|pair| pair[0].distance(&pair[1]))
            .sum()
    }

    fn furthest_traveled(&self) -> usize {
        let mut new_waypoints: Vec<Waypoint> = self.waypoints.clone();
        new_waypoints.sort_by_key(|&w| -(w as isize));
        let new_program: Program = Program {
            waypoints: new_waypoints,
        };

        new_program.distance_traveled()
    }
}

impl FromStr for Program {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut waypoints: Vec<Waypoint> = s
            .lines()
            .next()
            .unwrap()
            .chars()
            .map(|c| Waypoint::from_char(c).unwrap())
            .collect();
        // The robot is always starting on a Red waypoint
        waypoints.insert(0, Waypoint::Red);
        Ok(Program { waypoints })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_02.txt").expect("Cannot open input file");
    let m: Program = s.parse().unwrap();
    println!(
        "Part1: The robot will travel a distance of {}",
        m.distance_traveled()
    );
    println!(
        "Part2: The robot could travel a maximum of {}",
        m.furthest_traveled()
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "obbvb";
    const EXAMPLE_2: &str = "roygbv";
    const EXAMPLE_3: &str = "vbgyor";
    const EXAMPLE_4: &str = "vvvvvv";
    const EXAMPLE_5: &str = "rybryb";
    const EXAMPLE_6: &str = "vrvbvg";
    const EXAMPLE_7: &str = "groovyyoyo";
    const EXAMPLE_8: &str = "roygbvroygbvroygbv";

    #[test]
    fn test_1_part_1() {
        let p: Program = EXAMPLE_1.parse().unwrap();
        assert_eq!(p.distance_traveled(), 16);
    }
    #[test]
    fn test_2_part_1() {
        let p: Program = EXAMPLE_2.parse().unwrap();
        assert_eq!(p.distance_traveled(), 11);
    }
    #[test]
    fn test_3_part_1() {
        let p: Program = EXAMPLE_3.parse().unwrap();
        assert_eq!(p.distance_traveled(), 30);
    }
    #[test]
    fn test_4_part_1() {
        let p: Program = EXAMPLE_4.parse().unwrap();
        assert_eq!(p.distance_traveled(), 35);
    }
    #[test]
    fn test_1_part_2() {
        let p: Program = EXAMPLE_5.parse().unwrap();
        assert_eq!(p.furthest_traveled(), 32);
    }
    #[test]
    fn test_2_part_2() {
        let p: Program = EXAMPLE_6.parse().unwrap();
        assert_eq!(p.furthest_traveled(), 33);
    }
    #[test]
    fn test_3_part_2() {
        let p: Program = EXAMPLE_7.parse().unwrap();
        assert_eq!(p.furthest_traveled(), 55);
    }
    #[test]
    fn test_4_part_2() {
        let p: Program = EXAMPLE_8.parse().unwrap();
        assert_eq!(p.furthest_traveled(), 103);
    }
}
